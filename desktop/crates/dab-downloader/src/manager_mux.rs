use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use uuid::Uuid;

use crate::manager::{ActiveTask, DownloadManager};
use crate::models::{DownloadError, DownloadItem, DownloadStatus};
use crate::naming::{sanitize_filename, unique_filename};

impl DownloadManager {
    /// Downloads a video-only stream and an audio-only stream concurrently and
    /// internally muxes them into a single playable file (`preferred_name`).
    pub fn start_muxed_download(
        &self,
        video_url: &str,
        audio_url: &str,
        preferred_name: &str,
    ) -> Result<DownloadItem, DownloadError> {
        let v_url = video_url.trim();
        let a_url = audio_url.trim();
        if !(v_url.starts_with("http://") || v_url.starts_with("https://")) {
            return Err(DownloadError::InvalidUrl(v_url.to_string()));
        }
        if !(a_url.starts_with("http://") || a_url.starts_with("https://")) {
            return Err(DownloadError::InvalidUrl(a_url.to_string()));
        }

        let id = Uuid::new_v4().to_string();
        let file_name =
            unique_filename(&self.default_dir, &sanitize_filename(preferred_name.trim()));
        let save_path = self.default_dir.join(&file_name);

        let initial = DownloadItem {
            id: id.clone(),
            url: v_url.to_string(),
            file_name,
            save_path: save_path.clone(),
            total_bytes: None,
            downloaded_bytes: 0,
            speed_bps: 0,
            connections: 1,
            supports_ranges: false,
            status: DownloadStatus::Queued,
            error: None,
        };

        let cancel_flag = Arc::new(AtomicBool::new(false));
        let item_arc = Arc::new(Mutex::new(initial.clone()));
        self.tasks.lock().unwrap().insert(
            id.clone(),
            ActiveTask {
                cancel_flag: cancel_flag.clone(),
                item: item_arc.clone(),
            },
        );
        self.order.lock().unwrap().insert(0, id);

        let client = self.client.clone();
        let v_owned = v_url.to_string();
        let a_owned = a_url.to_string();
        let manager = self.clone();
        self.running.fetch_add(1, Ordering::SeqCst);

        tokio::spawn(async move {
            let res = crate::mux_worker::run_muxed_download(
                client,
                v_owned,
                a_owned,
                save_path.clone(),
                cancel_flag.clone(),
                item_arc.clone(),
            )
            .await;

            let cleanup_final = {
                let mut guard = item_arc.lock().unwrap();
                guard.speed_bps = 0;
                if cancel_flag.load(Ordering::Relaxed) {
                    guard.status = DownloadStatus::Cancelled;
                    true
                } else {
                    match res {
                        Ok(()) => {
                            guard.status = DownloadStatus::Completed;
                            false
                        }
                        Err(e) => {
                            guard.status = DownloadStatus::Failed;
                            guard.error = Some(e.to_string());
                            true
                        }
                    }
                }
            };
            if cleanup_final {
                let _ = tokio::fs::remove_file(&save_path).await;
            }
            manager.running.fetch_sub(1, Ordering::SeqCst);
            manager.pump();
        });

        Ok(initial)
    }
}
