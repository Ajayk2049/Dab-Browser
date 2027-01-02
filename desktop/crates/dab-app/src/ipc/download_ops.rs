use crate::state::{AppEvent, AppState};
use tao::event_loop::EventLoopProxy;
use wry::WebView;

use super::helpers::toast;

pub(super) fn queue_download_with_n_solver(
    state: &mut AppState,
    chrome: &WebView,
    proxy: &EventLoopProxy<AppEvent>,
    url: String,
    connections: u8,
    file_name: Option<String>,
    video_id: Option<String>,
) {
    if url.contains("googlevideo.com/") {
        let extracted_n = dab_yt::n_challenge::extract_n_param(&url);
        eprintln!(
            "[dab-yt] download requested: video_id={:?}, has_n={}, has_pot={}",
            video_id,
            extracted_n.is_some(),
            url.contains("pot=")
        );
        if let (Some(vid), Some(challenge)) = (video_id, extracted_n) {
            if let Some(solved) = state.n_solver.cached_solution(&vid, &challenge) {
                let rewritten = dab_yt::n_challenge::replace_n_param(&url, solved);
                start_download_internal(state, chrome, &rewritten, connections, file_name);
                return;
            }
            let job_id = uuid::Uuid::new_v4().to_string();
            state.n_solver.store_pending(
                job_id.clone(),
                crate::n_solver::PendingYtDownload {
                    url,
                    challenge: challenge.clone(),
                    video_id: vid.clone(),
                    connections,
                    file_name,
                },
            );
            toast(chrome, "Preparing YouTube stream…");
            crate::n_solver::spawn_prepare_job(job_id, vid, challenge, proxy.clone());
            return;
        }
    }
    start_download_internal(state, chrome, &url, connections, file_name);
}

pub(super) fn start_muxed_internal(
    state: &AppState,
    chrome: &WebView,
    video_url: &str,
    audio_url: &str,
    file_name: &str,
) {
    match state
        .downloader
        .start_muxed_download(video_url, audio_url, file_name)
    {
        Ok(item) => toast(chrome, &format!("Downloading & muxing {}", item.file_name)),
        Err(e) => toast(chrome, &format!("Download failed: {e}")),
    }
    push_downloads(state, chrome);
    state.push_state(chrome);
}

pub(super) fn supports_gvs_pot(url: &str) -> bool {
    // Mirrors Android youtube_downloader.dart: only IOS and ANDROID (not ANDROID_VR / VISIONOS).
    url.contains("c=IOS") || (url.contains("c=ANDROID") && !url.contains("c=ANDROID_VR"))
}

pub(super) fn spawn_yt_fetch(
    proxy: EventLoopProxy<AppEvent>,
    url: String,
    visitor_data: Option<String>,
    po_token: Option<String>,
) {
    tokio::spawn(async move {
        let payload = match dab_yt::fetch_with_tokens(
            &url,
            visitor_data.as_deref(),
            po_token.as_deref(),
        )
        .await
        {
            Ok(video) => serde_json::json!({ "ok": true, "video": video }),
            Err(e) => serde_json::json!({ "ok": false, "error": e.to_string() }),
        };
        let payload = serde_json::to_string(&payload).unwrap_or_else(|_| "{}".into());
        let _ = proxy.send_event(AppEvent::YtFetched { payload });
    });
}

pub(super) fn dispatch_pot_jobs(
    state: &AppState,
    chrome: &WebView,
    proxy: &EventLoopProxy<AppEvent>,
    jobs: Vec<crate::po_token::PendingPotJob>,
    pot: Option<&str>,
) {
    for job in jobs {
        match job {
            crate::po_token::PendingPotJob::Fetch { url, visitor_data } => {
                spawn_yt_fetch(
                    proxy.clone(),
                    url,
                    Some(visitor_data),
                    pot.map(str::to_string),
                );
            }
            crate::po_token::PendingPotJob::Single {
                url,
                connections,
                file_name,
            } => {
                let final_url = match pot {
                    Some(p) if supports_gvs_pot(&url) => dab_yt::pot_jnn::append_pot_param(&url, p),
                    _ => url,
                };
                start_download_internal(state, chrome, &final_url, connections, file_name);
            }
            crate::po_token::PendingPotJob::Muxed {
                video_url,
                audio_url,
                file_name,
            } => {
                let (v, a) = match pot {
                    Some(p) if supports_gvs_pot(&video_url) => (
                        dab_yt::pot_jnn::append_pot_param(&video_url, p),
                        dab_yt::pot_jnn::append_pot_param(&audio_url, p),
                    ),
                    _ => (video_url, audio_url),
                };
                start_muxed_internal(state, chrome, &v, &a, &file_name);
            }
        }
    }
}

pub(super) fn start_download_internal(
    state: &AppState,
    chrome: &WebView,
    url: &str,
    connections: u8,
    file_name: Option<String>,
) {
    match state
        .downloader
        .start_download_named(url, connections, file_name)
    {
        Ok(item) => toast(chrome, &format!("Downloading {}", item.file_name)),
        Err(e) => toast(chrome, &format!("Download failed: {e}")),
    }
    push_downloads(state, chrome);
    state.push_state(chrome);
}

pub(super) fn add_torrent_internal(
    state: &AppState,
    chrome: &WebView,
    source: &str,
    only_files: Option<Vec<usize>>,
) {
    match state.torrents.add_magnet_with_files(source, only_files) {
        Ok(item) => toast(chrome, &format!("Added torrent: {}", item.name)),
        Err(e) => toast(chrome, &format!("Could not add torrent: {e}")),
    }
    push_torrents(state, chrome);
    state.push_state(chrome);
}

pub(super) fn spawn_torrent_inspect(state: &AppState, proxy: EventLoopProxy<AppEvent>, source: String) {
    let mgr = state.torrents.clone();
    tokio::spawn(async move {
        let payload = match mgr.inspect_source(&source).await {
            Ok(info) => serde_json::json!({
                "source": source,
                "ok": true,
                "name": info.name,
                "total_bytes": info.total_bytes,
                "files": info.files,
            }),
            Err(e) => serde_json::json!({
                "source": source,
                "ok": false,
                "error": e.to_string(),
            }),
        };
        let _ = proxy.send_event(AppEvent::TorrentInspected { payload });
    });
}

pub(super) fn prompt_download_confirm(
    state: &AppState,
    chrome: &WebView,
    proxy: &EventLoopProxy<AppEvent>,
    mut payload: serde_json::Value,
) {
    let is_torrent = payload.get("kind").and_then(|v| v.as_str()) == Some("torrent");
    let save_dir = if is_torrent {
        state.torrents.output_dir().to_path_buf()
    } else {
        state.downloader.default_dir().to_path_buf()
    };
    if let Some((free, total)) = crate::download_probe::disk_space(&save_dir) {
        if let Some(obj) = payload.as_object_mut() {
            obj.insert("disk_free".to_string(), serde_json::json!(free));
            obj.insert("disk_total".to_string(), serde_json::json!(total));
        }
    }
    let _ = chrome.evaluate_script(&format!("window.__dabConfirmDownload({payload});"));
    if is_torrent {
        if let Some(source) = payload.get("source").and_then(|v| v.as_str()) {
            spawn_torrent_inspect(state, proxy.clone(), source.to_string());
        }
    } else if let Some(url) = payload.get("url").and_then(|v| v.as_str()) {
        if url.starts_with("http://") || url.starts_with("https://") {
            crate::download_probe::spawn_http_probe(proxy.clone(), url.to_string(), save_dir);
        }
    }
}

pub(super) fn push_downloads(state: &AppState, chrome: &WebView) {
    if let Ok(json) = serde_json::to_string(&state.downloader.list()) {
        let _ = chrome.evaluate_script(&format!("window.__dabShowDownloads({json});"));
    }
}

pub(super) fn push_torrents(state: &AppState, chrome: &WebView) {
    if let Ok(json) = serde_json::to_string(&state.torrents.list()) {
        let _ = chrome.evaluate_script(&format!("window.__dabShowTorrents({json});"));
    }
}
