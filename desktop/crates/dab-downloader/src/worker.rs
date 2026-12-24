use crate::models::{DownloadError, DownloadItem, DownloadStatus};
use crate::naming::{infer_filename, split_ranges, unique_filename};
use futures_util::StreamExt;
use reqwest::header::{ACCEPT_RANGES, CONTENT_DISPOSITION, CONTENT_LENGTH, RANGE, USER_AGENT};
use std::collections::VecDeque;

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
        let total = total_bytes.unwrap();
        item_arc.lock().unwrap().connections = effective_connections;
        match run_parallel(
            client.clone(),
            &url,
            &save_path,
            total,
            effective_connections as usize,
            cancel_flag.clone(),
            item_arc.clone(),
        )
        .await
        {
            Ok(()) => Ok(()),
            Err(ParallelOutcome::FallbackSingle) => {
                if cancel_flag.load(Ordering::Relaxed) {
                    return Ok(());
                }
                {
                    let mut g = item_arc.lock().unwrap();
                    g.connections = 1;
                    g.supports_ranges = false;
                    g.downloaded_bytes = 0;
                    g.speed_bps = 0;
                }
                run_single(client, &url, &save_path, cancel_flag, item_arc).await
            }
            Err(ParallelOutcome::Fatal(err)) => Err(err),
        }
    } else {
        item_arc.lock().unwrap().connections = 1;
        run_single(client, &url, &save_path, cancel_flag, item_arc).await
    }
}

enum ParallelOutcome {
    FallbackSingle,
    Fatal(DownloadError),
}

enum RangeErr {
    NotPartial,
    Throttle {
        resume_from: u64,
        end: u64,
        attempt: u8,
        err: DownloadError,
    },
    Fatal(DownloadError),
}

fn is_throttle_status(status: reqwest::StatusCode) -> bool {
    matches!(status.as_u16(), 429 | 503 | 502 | 504 | 403)
}

fn is_retryable_reqwest(err: &reqwest::Error) -> bool {
    err.is_connect() || err.is_timeout() || err.is_body() || err.is_request()
}

async fn run_parallel(
    client: Client,
    url: &str,
    save_path: &Path,
    total: u64,
    initial_parts: usize,
    cancel_flag: Arc<AtomicBool>,
    item_arc: Arc<Mutex<DownloadItem>>,
) -> Result<(), ParallelOutcome> {
    let file = tokio::fs::File::create(save_path)
        .await
        .map_err(|e| ParallelOutcome::Fatal(DownloadError::Io(e)))?;
    file.set_len(total)
        .await
        .map_err(|e| ParallelOutcome::Fatal(DownloadError::Io(e)))?;
    drop(file);

    let mut queue: VecDeque<(u64, u64, u8)> = split_ranges(total, initial_parts)
        .into_iter()
        .map(|(s, e)| (s, e, 0))
        .collect();
    let downloaded = Arc::new(AtomicU64::new(0));
    let speed_stop = Arc::new(AtomicBool::new(false));
    let speed_handle =
        spawn_speed_reporter(downloaded.clone(), speed_stop.clone(), item_arc.clone());

    let mut allowed = initial_parts.max(1);
    let mut epoch: u32 = 0;
    let mut set: tokio::task::JoinSet<(u32, Result<(), RangeErr>)> = tokio::task::JoinSet::new();
    let mut outcome: Result<(), ParallelOutcome> = Ok(());

    while !queue.is_empty() || !set.is_empty() {
        if cancel_flag.load(Ordering::Relaxed) {
            break;
        }
        while set.len() < allowed {
            let Some((start, end, attempt)) = queue.pop_front() else {
                break;
            };
            let client = client.clone();
            let url = url.to_string();
            let path = save_path.to_path_buf();
            let downloaded = downloaded.clone();
            let cancel_flag = cancel_flag.clone();
            let task_epoch = epoch;
            set.spawn(async move {
                let res = download_range(
                    client,
                    &url,
                    &path,
                    start,
                    end,
                    attempt,
                    downloaded,
                    cancel_flag,
                )
                .await;
                (task_epoch, res)
            });
        }
        let Some(joined) = set.join_next().await else {
            break;
        };
        match joined {
            Ok((_, Ok(()))) => {}
            Ok((_, Err(RangeErr::NotPartial))) => {
                outcome = Err(ParallelOutcome::FallbackSingle);
                break;
            }
            Ok((
                task_epoch,
                Err(RangeErr::Throttle {
                    resume_from,
                    end,
                    attempt,
                    err,
                }),
            )) => {
                // Step down once per wave (e.g. 8 -> 4 -> 2 -> 1) so a single burst
                // of rejections doesn't collapse straight to 1 connection.
                if task_epoch == epoch && allowed > 1 {
                    allowed = (allowed / 2).max(1);
                    epoch += 1;
                    item_arc.lock().unwrap().connections = allowed as u8;
                }
                if attempt >= 4 {
                    outcome = Err(if allowed == 1 && resume_from == 0 && downloaded.load(Ordering::Relaxed) == 0 {
                        ParallelOutcome::FallbackSingle
                    } else {
                        ParallelOutcome::Fatal(err)
                    });
                    break;
                }
                queue.push_front((resume_from, end, attempt + 1));
                tokio::time::sleep(Duration::from_millis(250 * u64::from(attempt + 1))).await;
            }
            Ok((_, Err(RangeErr::Fatal(err)))) => {
                outcome = Err(ParallelOutcome::Fatal(err));
                break;
            }
            Err(_) => {
                outcome = Err(ParallelOutcome::Fatal(DownloadError::Io(
                    std::io::Error::other("worker task failed"),
                )));
                break;
            }
        }
    }

    set.abort_all();
    while set.join_next().await.is_some() {}
    speed_stop.store(true, Ordering::Relaxed);
    let _ = speed_handle.await;
    outcome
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
    attempt: u8,
    downloaded: Arc<AtomicU64>,
    cancel_flag: Arc<AtomicBool>,
) -> Result<(), RangeErr> {
    if start > end || cancel_flag.load(Ordering::Relaxed) {
        return Ok(());
    }
    let range_header = format!("bytes={start}-{end}");
    let resp = match apply_headers(client.get(url).header(RANGE, range_header), url)
        .send()
        .await
    {
        Ok(r) => r,
        Err(e) if is_retryable_reqwest(&e) => {
            return Err(RangeErr::Throttle {
                resume_from: start,
                end,
                attempt,
                err: DownloadError::Network(e),
            });
        }
        Err(e) => return Err(RangeErr::Fatal(DownloadError::Network(e))),
    };

    let status = resp.status();
    if is_throttle_status(status) {
        let err = resp.error_for_status().unwrap_err();
        return Err(RangeErr::Throttle {
            resume_from: start,
            end,
            attempt,
            err: DownloadError::Network(err),
        });
    }
    if !status.is_success() {
        let err = resp.error_for_status().unwrap_err();
        return Err(RangeErr::Fatal(DownloadError::Network(err)));
    }
    if status.as_u16() != 206 {
        return Err(RangeErr::NotPartial);
    }

    let mut file = tokio::fs::OpenOptions::new()
        .write(true)
        .open(path)
        .await
        .map_err(|e| RangeErr::Fatal(DownloadError::Io(e)))?;
    file.seek(std::io::SeekFrom::Start(start))
        .await
        .map_err(|e| RangeErr::Fatal(DownloadError::Io(e)))?;

    let mut written = 0u64;
    let mut stream = resp.bytes_stream();
    while let Some(chunk) = stream.next().await {
        if cancel_flag.load(Ordering::Relaxed) {
            return Ok(());
        }
        let bytes = match chunk {
            Ok(b) => b,
            Err(e) if is_retryable_reqwest(&e) => {
                let _ = file.flush().await;
                return Err(RangeErr::Throttle {
                    resume_from: start + written,
                    end,
                    attempt,
                    err: DownloadError::Network(e),
                });
            }
            Err(e) => return Err(RangeErr::Fatal(DownloadError::Network(e))),
        };
        file.write_all(&bytes)
            .await
            .map_err(|e| RangeErr::Fatal(DownloadError::Io(e)))?;
        written += bytes.len() as u64;
        downloaded.fetch_add(bytes.len() as u64, Ordering::Relaxed);
    }
    file.flush()
        .await
        .map_err(|e| RangeErr::Fatal(DownloadError::Io(e)))?;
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
