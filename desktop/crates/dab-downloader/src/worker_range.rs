use crate::models::{DownloadError, DownloadItem};
use crate::naming::split_ranges;
use crate::worker::{apply_headers, spawn_speed_reporter};
use futures_util::StreamExt;
use reqwest::header::RANGE;
use reqwest::Client;
use std::collections::VecDeque;
use std::path::Path;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tokio::io::{AsyncSeekExt, AsyncWriteExt};

pub(crate) enum ParallelOutcome {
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

pub(crate) async fn run_parallel(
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
                    outcome = Err(
                        if allowed == 1
                            && resume_from == 0
                            && downloaded.load(Ordering::Relaxed) == 0
                        {
                            ParallelOutcome::FallbackSingle
                        } else {
                            ParallelOutcome::Fatal(err)
                        },
                    );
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
