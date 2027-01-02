use crate::state::{AppEvent, AppState};
use dab_downloader::DownloadStatus;
use tao::event_loop::EventLoopProxy;
use wry::WebView;

use super::download_ops::{
    add_torrent_internal, prompt_download_confirm, push_downloads, push_torrents,
    queue_download_with_n_solver, spawn_torrent_inspect, start_muxed_internal,
};
use super::helpers::{open_file, open_folder, toast};
use super::IpcCommand;

/// Handles download, BitTorrent, and YouTube IPC commands.
pub(super) fn handle_download_command(
    state: &mut AppState,
    chrome: &WebView,
    proxy: &EventLoopProxy<AppEvent>,
    cmd: IpcCommand,
) {
    match cmd {
        IpcCommand::StartDownload {
            url,
            connections,
            file_name,
            video_id,
            force,
        } => {
            let connections = connections
                .filter(|n| *n > 0)
                .unwrap_or(state.settings.download_parts)
                .clamp(1, 16);
            if state.settings.download_confirm_direct && !force.unwrap_or(false) {
                prompt_download_confirm(
                    state,
                    chrome,
                    proxy,
                    serde_json::json!({
                        "kind": "direct",
                        "url": url,
                        "connections": connections,
                        "file_name": file_name,
                        "video_id": video_id,
                    }),
                );
            } else {
                queue_download_with_n_solver(
                    state,
                    chrome,
                    proxy,
                    url,
                    connections,
                    file_name,
                    video_id,
                );
            }
        }
        IpcCommand::ProbeDownload { url } => {
            if url.starts_with("http://") || url.starts_with("https://") {
                crate::download_probe::spawn_http_probe(
                    proxy.clone(),
                    url,
                    state.downloader.default_dir().to_path_buf(),
                );
            }
        }
        IpcCommand::StartMuxedDownload {
            video_url,
            audio_url,
            file_name,
            video_id: _,
        } => {
            start_muxed_internal(state, chrome, &video_url, &audio_url, &file_name);
        }
        IpcCommand::CancelDownload { id } => {
            let _ = state.downloader.cancel(&id);
            push_downloads(state, chrome);
            state.push_state(chrome);
        }
        IpcCommand::RemoveDownload { id } => {
            let _ = state.downloader.remove(&id);
            push_downloads(state, chrome);
            state.push_state(chrome);
        }
        IpcCommand::ListDownloads => push_downloads(state, chrome),
        IpcCommand::OpenDownloadsDir => open_folder(state.downloader.default_dir()),
        IpcCommand::OpenDownloadedFile { id } => {
            if let Some(item) = state.downloader.list().into_iter().find(|d| d.id == id) {
                if item.status == DownloadStatus::Completed && item.save_path.exists() {
                    open_file(&item.save_path);
                } else {
                    toast(chrome, "File is not ready yet");
                }
            }
        }
        IpcCommand::AddTorrent {
            source,
            force,
            file_indices,
        } => {
            if state.settings.download_confirm_torrent && !force.unwrap_or(false) {
                prompt_download_confirm(
                    state,
                    chrome,
                    proxy,
                    serde_json::json!({ "kind": "torrent", "source": source }),
                );
            } else {
                add_torrent_internal(state, chrome, &source, file_indices);
            }
        }
        IpcCommand::InspectTorrent { source } => {
            spawn_torrent_inspect(state, proxy.clone(), source);
        }
        IpcCommand::ToggleTorrent { id } => {
            if let Ok(paused) = state.torrents.toggle_pause(&id) {
                toast(
                    chrome,
                    if paused {
                        "Torrent paused"
                    } else {
                        "Torrent resumed"
                    },
                );
            }
            push_torrents(state, chrome);
            state.push_state(chrome);
        }
        IpcCommand::RemoveTorrent { id, delete_files } => {
            let _ = state.torrents.remove(&id, delete_files);
            push_torrents(state, chrome);
            state.push_state(chrome);
        }
        IpcCommand::ListTorrentFiles { id, silent } => match state.torrents.list_files(&id) {
            Ok(files) => {
                if let Ok(json) =
                    serde_json::to_string(&serde_json::json!({ "id": id, "files": files }))
                {
                    let _ = chrome.evaluate_script(&format!(
                        "window.__dabShowTorrentFiles && window.__dabShowTorrentFiles({json});"
                    ));
                }
            }
            Err(e) if !silent => toast(chrome, &format!("Could not list torrent files: {e}")),
            Err(_) => {}
        },
        IpcCommand::SetTorrentFiles { id, file_indices } => {
            if let Err(e) = state.torrents.set_selected_files(&id, file_indices) {
                toast(chrome, &format!("Could not update torrent files: {e}"));
            }
        }
        IpcCommand::OpenTorrentFile { id, file_index } => {
            match state.torrents.get_file_path(&id, file_index) {
                Ok(path) if path.exists() => open_file(&path),
                Ok(_) => toast(chrome, "File has not been downloaded yet"),
                Err(e) => toast(chrome, &format!("Could not open torrent file: {e}")),
            }
        }
        IpcCommand::ListTorrents => push_torrents(state, chrome),
        IpcCommand::OpenTorrentsDir => open_folder(state.torrents.output_dir()),
        IpcCommand::YtFetch { url } => {
            let proxy = proxy.clone();
            tokio::spawn(async move {
                let vd = match dab_yt::extract_video_id_pub(&url) {
                    Some(vid) => dab_yt::pot_jnn::fetch_visitor_data(&vid).await.ok(),
                    None => None,
                };
                let _ = proxy.send_event(AppEvent::YtVisitorReady {
                    url,
                    visitor_data: vd,
                });
            });
        }
        _ => {}
    }
}
