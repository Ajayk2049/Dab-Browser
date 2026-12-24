use crate::state::AppEvent;
use reqwest::header::{ACCEPT_RANGES, CONTENT_DISPOSITION, CONTENT_LENGTH, CONTENT_RANGE, RANGE};
use reqwest::Client;
use std::path::Path;
use std::time::Duration;
use tao::event_loop::EventLoopProxy;

const PROBE_UA: &str = "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36 DabBrowser/0.4";

/// Returns `(available_bytes, total_bytes)` for the volume backing `dir`.
#[cfg(target_os = "windows")]
pub fn disk_space(dir: &Path) -> Option<(u64, u64)> {
    use windows::core::HSTRING;
    use windows::Win32::Storage::FileSystem::GetDiskFreeSpaceExW;

    let mut cur = Some(dir);
    let existing = loop {
        match cur {
            Some(p) if p.exists() => break p,
            Some(p) => cur = p.parent(),
            None => return None,
        }
    };
    let hdir = HSTRING::from(existing.to_string_lossy().as_ref());
    let mut avail: u64 = 0;
    let mut total: u64 = 0;
    let ok = unsafe { GetDiskFreeSpaceExW(&hdir, Some(&mut avail), Some(&mut total), None) };
    if ok.is_ok() && total > 0 {
        Some((avail, total))
    } else {
        None
    }
}

#[cfg(not(target_os = "windows"))]
pub fn disk_space(_dir: &Path) -> Option<(u64, u64)> {
    None
}

/// Probes HTTP metadata (`Content-Length`, `Accept-Ranges`, `Content-Disposition`,
/// final redirect URL) off the UI thread and sends `AppEvent::DownloadProbed`.
pub fn spawn_http_probe(proxy: EventLoopProxy<AppEvent>, url: String, save_dir: std::path::PathBuf) {
    let disk = disk_space(&save_dir);
    std::thread::spawn(move || {
        let rt = match tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
        {
            Ok(rt) => rt,
            Err(_) => return,
        };
        let payload = rt.block_on(async move {
            let client = match Client::builder()
                .user_agent(PROBE_UA)
                .connect_timeout(Duration::from_secs(5))
                .timeout(Duration::from_secs(6))
                .build()
            {
                Ok(c) => c,
                Err(_) => {
                    return serde_json::json!({
                        "url": url,
                        "ok": false,
                        "disk_free": disk.map(|d| d.0),
                        "disk_total": disk.map(|d| d.1),
                    });
                }
            };

            let mut total_bytes: Option<u64> = None;
            let mut supports_resume = false;
            let mut content_disp: Option<String> = None;
            let mut final_url = url.clone();
            let mut ok = false;

            if let Ok(resp) = client.head(&url).send().await {
                if resp.status().is_success() || resp.status().is_redirection() {
                    ok = true;
                    final_url = resp.url().to_string();
                    total_bytes = resp
                        .headers()
                        .get(CONTENT_LENGTH)
                        .and_then(|v| v.to_str().ok())
                        .and_then(|s| s.trim().parse::<u64>().ok())
                        .filter(|n| *n > 0);
                    supports_resume = resp
                        .headers()
                        .get(ACCEPT_RANGES)
                        .and_then(|v| v.to_str().ok())
                        .is_some_and(|s| s.to_ascii_lowercase().contains("bytes"));
                    content_disp = resp
                        .headers()
                        .get(CONTENT_DISPOSITION)
                        .and_then(|v| v.to_str().ok())
                        .map(str::to_string);
                }
            }

            // Fallback to a 1-byte Range GET when HEAD fails or omits length/resume headers.
            if !ok || total_bytes.is_none() || !supports_resume {
                if let Ok(resp) = client.get(&url).header(RANGE, "bytes=0-0").send().await {
                    let status = resp.status().as_u16();
                    if status == 206 || resp.status().is_success() {
                        ok = true;
                        final_url = resp.url().to_string();
                        if status == 206 {
                            supports_resume = true;
                        }
                        if total_bytes.is_none() {
                            total_bytes = resp
                                .headers()
                                .get(CONTENT_RANGE)
                                .and_then(|v| v.to_str().ok())
                                .and_then(parse_content_range_total)
                                .or_else(|| {
                                    resp.headers()
                                        .get(CONTENT_LENGTH)
                                        .and_then(|v| v.to_str().ok())
                                        .and_then(|s| s.trim().parse::<u64>().ok())
                                        .filter(|n| *n > 1)
                                });
                        }
                        if !supports_resume {
                            supports_resume = resp
                                .headers()
                                .get(ACCEPT_RANGES)
                                .and_then(|v| v.to_str().ok())
                                .is_some_and(|s| s.to_ascii_lowercase().contains("bytes"));
                        }
                        if content_disp.is_none() {
                            content_disp = resp
                                .headers()
                                .get(CONTENT_DISPOSITION)
                                .and_then(|v| v.to_str().ok())
                                .map(str::to_string);
                        }
                    }
                }
            }

            let file_name = if ok {
                Some(dab_downloader::infer_filename(&final_url, content_disp.as_deref()))
            } else {
                None
            };

            serde_json::json!({
                "url": url,
                "final_url": final_url,
                "ok": ok,
                "file_name": file_name,
                "total_bytes": total_bytes,
                "supports_resume": supports_resume,
                "disk_free": disk.map(|d| d.0),
                "disk_total": disk.map(|d| d.1),
            })
        });
        let _ = proxy.send_event(AppEvent::DownloadProbed { payload });
    });
}

fn parse_content_range_total(header: &str) -> Option<u64> {
    let (_, total) = header.rsplit_once('/')?;
    let total = total.trim();
    if total == "*" {
        return None;
    }
    total.parse::<u64>().ok().filter(|n| *n > 0)
}
