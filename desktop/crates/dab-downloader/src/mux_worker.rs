use crate::models::{DownloadError, DownloadItem, DownloadStatus};
use crate::worker::apply_headers;
use futures_util::StreamExt;
use reqwest::header::{CONTENT_LENGTH, CONTENT_RANGE, RANGE};
use reqwest::Client;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use tokio::io::AsyncWriteExt;

/// Mirrors Dab Browser Android (`DownloadEngine.kt`): single sequential
/// connection using bounded Range slices avoids `googlevideo.com` per-stream
/// throttling (especially the ~97% audio slowdown) without triggering 403s.
const VIDEO_SLICE_BYTES: u64 = 4 * 1024 * 1024; // 4 MiB
const AUDIO_SLICE_BYTES: u64 = 1 * 1024 * 1024; // 1 MiB

pub(crate) async fn run_muxed_download(
    client: Client,
    video_url: String,
    audio_url: String,
    final_path: PathBuf,
    cancel_flag: Arc<AtomicBool>,
    item_arc: Arc<Mutex<DownloadItem>>,
) -> Result<(), DownloadError> {
    let tmp_dir = dirs::data_local_dir()
        .unwrap_or_else(std::env::temp_dir)
        .join("DabBrowser")
        .join("mux_tmp");
    tokio::fs::create_dir_all(&tmp_dir).await?;
    if let Some(parent) = final_path.parent() {
        tokio::fs::create_dir_all(parent).await?;
    }

    let id = item_arc.lock().unwrap().id.clone();
    let ext = final_path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("mp4");
    let v_tmp = tmp_dir.join(format!("{id}.video.{ext}"));
    let a_tmp = tmp_dir.join(format!(
        "{id}.audio.{}",
        if ext.eq_ignore_ascii_case("webm") { "webm" } else { "m4a" }
    ));

    let v_clen = extract_query_clen(&video_url);
    let a_clen = extract_query_clen(&audio_url);
    let downloaded = Arc::new(AtomicU64::new(0));
    let total_known = Arc::new(AtomicU64::new(v_clen.unwrap_or(0) + a_clen.unwrap_or(0)));
    {
        let mut g = item_arc.lock().unwrap();
        g.status = DownloadStatus::Downloading;
        if let (Some(vc), Some(ac)) = (v_clen, a_clen) {
            g.total_bytes = Some(vc + ac);
        }
    }

    let stop_reporter = Arc::new(AtomicBool::new(false));
    let reporter = spawn_reporter(downloaded.clone(), total_known.clone(), stop_reporter.clone(), item_arc.clone());

    let v_res = download_stream(&client, "video", &video_url, &v_tmp, v_clen, VIDEO_SLICE_BYTES, &downloaded, &total_known, &cancel_flag).await;
    let download_result = if v_res.is_ok() && !cancel_flag.load(Ordering::Relaxed) {
        download_stream(&client, "audio", &audio_url, &a_tmp, a_clen, AUDIO_SLICE_BYTES, &downloaded, &total_known, &cancel_flag).await
    } else {
        v_res
    };

    stop_reporter.store(true, Ordering::Relaxed);
    let _ = reporter.await;

    if cancel_flag.load(Ordering::Relaxed) || download_result.is_err() {
        let _ = tokio::fs::remove_file(&v_tmp).await;
        let _ = tokio::fs::remove_file(&a_tmp).await;
        return download_result;
    }

    {
        let mut g = item_arc.lock().unwrap();
        g.status = DownloadStatus::Muxing;
        g.speed_bps = 0;
    }

    let (v_for_mux, a_for_mux, out_for_mux) = (v_tmp.clone(), a_tmp.clone(), final_path.clone());
    let mux_res = tokio::task::spawn_blocking(move || dab_muxer::mux(&v_for_mux, &a_for_mux, &out_for_mux))
        .await
        .map_err(|e| DownloadError::Io(std::io::Error::other(format!("mux task join: {e}"))))?
        .map_err(|e| DownloadError::Io(std::io::Error::other(format!("mux failed: {e}"))));

    let _ = tokio::fs::remove_file(&v_tmp).await;
    let _ = tokio::fs::remove_file(&a_tmp).await;
    mux_res?;

    if let Ok(meta) = tokio::fs::metadata(&final_path).await {
        let mut g = item_arc.lock().unwrap();
        g.total_bytes = Some(meta.len());
        g.downloaded_bytes = meta.len();
    }
    Ok(())
}

#[allow(clippy::too_many_arguments)]
async fn download_stream(
    client: &Client,
    label: &str,
    url: &str,
    path: &Path,
    known_len: Option<u64>,
    slice_bytes: u64,
    downloaded: &Arc<AtomicU64>,
    total_known: &Arc<AtomicU64>,
    cancel_flag: &Arc<AtomicBool>,
) -> Result<(), DownloadError> {
    if let Some(total) = known_len.filter(|&n| n > slice_bytes) {
        match download_sliced(client, url, path, total, slice_bytes, downloaded, cancel_flag).await {
            Ok(true) => return Ok(()),
            Ok(false) => {
                // Only fall back to plain GET when slice 0 returned 403/empty.
                downloaded.store(
                    downloaded.load(Ordering::Relaxed).saturating_sub(
                        tokio::fs::metadata(path).await.map(|m| m.len()).unwrap_or(0),
                    ),
                    Ordering::Relaxed,
                );
            }
            Err(e) => return Err(e),
        }
    }

    let mut resp = apply_headers(client.get(url), url).send().await?;
    if resp.status().as_u16() == 403 {
        resp = apply_headers(client.get(url).header(RANGE, "bytes=0-"), url).send().await?;
    }
    if !resp.status().is_success() {
        eprintln!("[dab-mux] {label} stream returned HTTP {}", resp.status().as_u16());
    }
    let resp = resp.error_for_status()?;
    if known_len.is_none() {
        if let Some(len) = extract_total_len(&resp) {
            total_known.fetch_add(len, Ordering::Relaxed);
        }
    }

    let mut file = tokio::fs::File::create(path).await?;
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

async fn download_sliced(
    client: &Client,
    url: &str,
    path: &Path,
    total: u64,
    slice_bytes: u64,
    downloaded: &Arc<AtomicU64>,
    cancel_flag: &Arc<AtomicBool>,
) -> Result<bool, DownloadError> {
    let mut file = tokio::fs::File::create(path).await?;
    let mut offset = 0u64;
    while offset < total {
        if cancel_flag.load(Ordering::Relaxed) {
            return Ok(true);
        }
        let end = (offset + slice_bytes - 1).min(total - 1);
        let range = format!("bytes={offset}-{end}");
        let resp = apply_headers(client.get(url).header(RANGE, range), url).send().await?;
        if resp.status().as_u16() == 403 {
            // Only fall back to plain GET if the very first slice failed;
            // mid-stream 403s indicate YouTube's GVS ~24 MiB PO-token wall.
            if offset == 0 {
                return Ok(false);
            }
            return Err(DownloadError::Io(std::io::Error::other(format!(
                "HTTP 403 at byte {offset} / {total} (YouTube GVS PO-token wall)"
            ))));
        }
        let resp = resp.error_for_status()?;
        let is_full_200 = resp.status().as_u16() == 200;
        let mut stream = resp.bytes_stream();
        let mut got = 0u64;
        while let Some(chunk) = stream.next().await {
            if cancel_flag.load(Ordering::Relaxed) {
                return Ok(true);
            }
            let bytes = chunk?;
            file.write_all(&bytes).await?;
            let n = bytes.len() as u64;
            got += n;
            downloaded.fetch_add(n, Ordering::Relaxed);
        }
        if got == 0 {
            return Ok(false);
        }
        if is_full_200 {
            break;
        }
        offset += got;
    }
    file.flush().await?;
    Ok(true)
}

fn extract_query_clen(url: &str) -> Option<u64> {
    url.split(['?', '&'])
        .find_map(|kv| kv.strip_prefix("clen="))
        .and_then(|v| v.parse::<u64>().ok())
        .filter(|&n| n > 0)
}

fn extract_total_len(resp: &reqwest::Response) -> Option<u64> {
    if let Some(cr) = resp.headers().get(CONTENT_RANGE).and_then(|v| v.to_str().ok()) {
        if let Some((_, total)) = cr.rsplit_once('/') {
            if let Ok(n) = total.parse::<u64>() {
                if n > 0 {
                    return Some(n);
                }
            }
        }
    }
    resp.headers()
        .get(CONTENT_LENGTH)
        .and_then(|v| v.to_str().ok())
        .and_then(|s| s.parse::<u64>().ok())
        .filter(|n| *n > 0)
}

fn spawn_reporter(
    downloaded: Arc<AtomicU64>,
    total_known: Arc<AtomicU64>,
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
            let total = total_known.load(Ordering::Relaxed);
            let dt = now.duration_since(last_time).as_secs_f64().max(0.001);
            let speed = ((current.saturating_sub(last_bytes)) as f64 / dt) as u64;
            let mut g = item_arc.lock().unwrap();
            if g.status == DownloadStatus::Downloading {
                g.downloaded_bytes = current;
                g.speed_bps = speed;
                if total > 0 {
                    g.total_bytes = Some(total);
                }
            }
            last_bytes = current;
            last_time = now;
        }
    })
}
