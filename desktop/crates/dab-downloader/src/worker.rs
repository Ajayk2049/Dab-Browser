use crate::models::{DownloadError, DownloadItem, DownloadStatus};
use crate::naming::{infer_filename, split_ranges, unique_filename};
use futures_util::StreamExt;
use reqwest::header::{ACCEPT_RANGES, CONTENT_DISPOSITION, CONTENT_LENGTH, RANGE, USER_AGENT};

const YT_VISIONOS_UA: &str =
    "com.google.visionos.youtube/1.02(RealityDevice14,1; U; CPU visionOS 25_6_0 like Mac OS X;)";
const YT_ANDROID_VR_UA: &str =
    "com.google.android.apps.youtube.vr.oculus/1.65.10 (Linux; U; Android 12L; eureka-user Build/SQ3A.220605.009.A1) gzip";
const YT_IOS_UA: &str =
    "com.google.ios.youtube/21.26.4 (iPhone16,2; U; CPU iOS 18_3_2 like Mac OS X;)";
const YT_ANDROID_UA: &str =
    "com.google.android.youtube/20.10.38 (Linux; U; Android 14) gzip";

fn is_googlevideo(url: &str) -> bool {
    url.contains("googlevideo.com/")
}

fn yt_user_agent_for(url: &str) -> &'static str {
    if url.contains("c=VISIONOS") {
        YT_VISIONOS_UA
    } else if url.contains("c=IOS") {
        YT_IOS_UA
    } else if url.contains("c=ANDROID_VR") {
        YT_ANDROID_VR_UA
    } else if url.contains("c=ANDROID") {
        YT_ANDROID_UA
    } else {
        YT_VISIONOS_UA
    }
}

pub(crate) fn apply_headers(req: reqwest::RequestBuilder, url: &str) -> reqwest::RequestBuilder {
    if is_googlevideo(url) {
        req.header(USER_AGENT, yt_user_agent_for(url))
            .header("Accept-Encoding", "identity")
            .header("Cookie", "SOCS=CAE=")
    } else {
        req
    }
}
use reqwest::Client;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use tokio::io::{AsyncSeekExt, AsyncWriteExt};

pub(crate) async fn run_download(
    client: Client,
    url: String,
    default_dir: PathBuf,
    requested_connections: u8,
    preferred_name: Option<String>,
    cancel_flag: Arc<AtomicBool>,
    item_arc: Arc<Mutex<DownloadItem>>,
) -> Result<(), DownloadError> {
    tokio::fs::create_dir_all(&default_dir).await?;
    if cancel_flag.load(Ordering::Relaxed) {
        return Ok(());
    }

    let effective_connections = if is_googlevideo(&url) {
        1
    } else {
        requested_connections
    };
    let head = apply_headers(client.head(&url), &url).send().await.ok();
    let (total_bytes, supports_ranges, cd_name) = if let Some(resp) = head {
        let total = resp
            .headers()
            .get(CONTENT_LENGTH)
            .and_then(|v| v.to_str().ok())
            .and_then(|s| s.parse::<u64>().ok());
        let accept_ranges = resp
            .headers()
            .get(ACCEPT_RANGES)
            .and_then(|v| v.to_str().ok())
            .is_some_and(|s| s.eq_ignore_ascii_case("bytes"));
        let cd = resp
            .headers()
            .get(CONTENT_DISPOSITION)
            .and_then(|v| v.to_str().ok())
            .map(str::to_string);
        (total, accept_ranges && total.is_some_and(|n| n > 0), cd)
    } else {
        (None, false, None)
    };

    let desired = match preferred_name {
        Some(name) => crate::naming::sanitize_filename(name.trim()),
        None => infer_filename(&url, cd_name.as_deref()),
    };
    let file_name = unique_filename(&default_dir, &desired);
    let save_path = default_dir.join(&file_name);

    {
        let mut g = item_arc.lock().unwrap();
        g.file_name = file_name;
        g.save_path = save_path.clone();
        g.total_bytes = total_bytes;
        g.supports_ranges = supports_ranges;
        g.status = DownloadStatus::Downloading;
    }

    let use_parallel = supports_ranges
        && effective_connections > 1
        && total_bytes.is_some_and(|t| t >= 1024 * 256);

    if use_parallel {
        run_parallel(
            client,
            &url,
            &save_path,
            total_bytes.unwrap(),
            effective_connections as usize,
            cancel_flag,
            item_arc,
        )
        .await
    } else {
        run_single(client, &url, &save_path, cancel_flag, item_arc).await
    }
}

async fn run_parallel(
    client: Client,
    url: &str,
    save_path: &Path,
    total: u64,
    parts: usize,
    cancel_flag: Arc<AtomicBool>,
    item_arc: Arc<Mutex<DownloadItem>>,
) -> Result<(), DownloadError> {
    let file = tokio::fs::File::create(save_path).await?;
    file.set_len(total).await?;
    drop(file);

    let ranges = split_ranges(total, parts);
    let downloaded = Arc::new(AtomicU64::new(0));
    let speed_stop = Arc::new(AtomicBool::new(false));
    let speed_handle = spawn_speed_reporter(downloaded.clone(), speed_stop.clone(), item_arc);

    let mut handles = Vec::with_capacity(ranges.len());
    for (start, end) in ranges {
        let client = client.clone();
        let url = url.to_string();
        let path = save_path.to_path_buf();
        let downloaded = downloaded.clone();
        let cancel_flag = cancel_flag.clone();
        handles.push(tokio::spawn(async move {
            download_range(client, &url, &path, start, end, downloaded, cancel_flag).await
        }));
    }

    let mut first_err: Option<DownloadError> = None;
    for h in handles {
        match h.await {
            Ok(Ok(())) => {}
            Ok(Err(e)) if first_err.is_none() => first_err = Some(e),
            Err(_) if first_err.is_none() => {
                first_err = Some(DownloadError::Io(std::io::Error::other(
                    "worker task failed",
                )));
            }
            _ => {}
        }
    }
    speed_stop.store(true, Ordering::Relaxed);
    let _ = speed_handle.await;

    if let Some(err) = first_err {
        return Err(err);
    }
    Ok(())
}

async fn run_single(
    client: Client,
    url: &str,
    save_path: &Path,
    cancel_flag: Arc<AtomicBool>,
    item_arc: Arc<Mutex<DownloadItem>>,
) -> Result<(), DownloadError> {
    let downloaded = Arc::new(AtomicU64::new(0));
    let speed_stop = Arc::new(AtomicBool::new(false));
    let speed_handle =
        spawn_speed_reporter(downloaded.clone(), speed_stop.clone(), item_arc.clone());

    let resp = apply_headers(client.get(url), url).send().await?.error_for_status()?;
    if let Some(len) = resp.content_length() {
        item_arc.lock().unwrap().total_bytes = Some(len);
    }

    let mut file = tokio::fs::File::create(save_path).await?;
    let mut stream = resp.bytes_stream();
    while let Some(chunk) = stream.next().await {
        if cancel_flag.load(Ordering::Relaxed) {
            break;
        }
        let bytes = chunk?;
        file.write_all(&bytes).await?;
        downloaded.fetch_add(bytes.len() as u64, Ordering::Relaxed);
    }
    file.flush().await?;
    speed_stop.store(true, Ordering::Relaxed);
    let _ = speed_handle.await;
    Ok(())
}

async fn download_range(
    client: Client,
    url: &str,
    path: &Path,
    start: u64,
    end: u64,
    downloaded: Arc<AtomicU64>,
    cancel_flag: Arc<AtomicBool>,
) -> Result<(), DownloadError> {
    let range_header = format!("bytes={start}-{end}");
    let resp = apply_headers(client.get(url).header(RANGE, range_header), url)
        .send()
        .await?
        .error_for_status()?;

    let mut file = tokio::fs::OpenOptions::new().write(true).open(path).await?;
    file.seek(std::io::SeekFrom::Start(start)).await?;

    let mut stream = resp.bytes_stream();
    while let Some(chunk) = stream.next().await {
        if cancel_flag.load(Ordering::Relaxed) {
            return Ok(());
        }
        let bytes = chunk?;
        file.write_all(&bytes).await?;
        downloaded.fetch_add(bytes.len() as u64, Ordering::Relaxed);
    }
    file.flush().await?;
    Ok(())
}

fn spawn_speed_reporter(
    downloaded: Arc<AtomicU64>,
    stop: Arc<AtomicBool>,
    item_arc: Arc<Mutex<DownloadItem>>,
) -> tokio::task::JoinHandle<()> {
    tokio::spawn(async move {
        let mut last_bytes = 0u64;
        let mut last_time = Instant::now();
        while !stop.load(Ordering::Relaxed) {
            tokio::time::sleep(Duration::from_millis(250)).await;
            let now = Instant::now();
            let current = downloaded.load(Ordering::Relaxed);
            let dt = now.duration_since(last_time).as_secs_f64().max(0.001);
            let speed = ((current.saturating_sub(last_bytes)) as f64 / dt) as u64;
            let mut g = item_arc.lock().unwrap();
            g.downloaded_bytes = current;
            g.speed_bps = speed;
            last_bytes = current;
            last_time = now;
        }
    })
}
