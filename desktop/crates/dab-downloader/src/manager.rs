use crate::models::{DownloadError, DownloadItem, DownloadStatus};
use crate::naming::{infer_filename, sanitize_filename, unique_filename};
use crate::worker::run_download;
use reqwest::Client;
use std::collections::{HashMap, VecDeque};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use uuid::Uuid;

pub(crate) struct ActiveTask {
    pub(crate) cancel_flag: Arc<AtomicBool>,
    pub(crate) item: Arc<Mutex<DownloadItem>>,
}

struct PendingJob {
    id: String,
    url: String,
    connections: u8,
    preferred_name: Option<String>,
    cancel_flag: Arc<AtomicBool>,
    item: Arc<Mutex<DownloadItem>>,
}

/// Multi-threaded HTTP range download manager (1–16 parallel connections)
/// with a bounded concurrent-download queue.
#[derive(Clone)]
pub struct DownloadManager {
    pub(crate) client: Client,
    pub(crate) default_dir: PathBuf,
    pub(crate) tasks: Arc<Mutex<HashMap<String, ActiveTask>>>,
    pub(crate) order: Arc<Mutex<Vec<String>>>,
    pending: Arc<Mutex<VecDeque<PendingJob>>>,
    pump_lock: Arc<Mutex<()>>,
    pub(crate) running: Arc<AtomicUsize>,
    max_concurrent: Arc<AtomicUsize>,
}

impl DownloadManager {
    pub fn new_default() -> Self {
        let default_dir = dirs::download_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join("DabBrowser");
        let _ = std::fs::create_dir_all(&default_dir);
        Self::new(default_dir)
    }

    pub fn new(default_dir: PathBuf) -> Self {
        let client = Client::builder()
            .user_agent("Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36 DabBrowser/0.4")
            .connect_timeout(Duration::from_secs(15))
            .build()
            .expect("failed to build reqwest client");
        Self {
            client,
            default_dir,
            tasks: Arc::new(Mutex::new(HashMap::new())),
            order: Arc::new(Mutex::new(Vec::new())),
            pending: Arc::new(Mutex::new(VecDeque::new())),
            pump_lock: Arc::new(Mutex::new(())),
            running: Arc::new(AtomicUsize::new(0)),
            max_concurrent: Arc::new(AtomicUsize::new(3)),
        }
    }

    pub fn default_dir(&self) -> &Path {
        &self.default_dir
    }

    /// Sets how many downloads may transfer at once (clamped to 1..=999).
    /// Newly freed slots start queued downloads immediately.
    pub fn set_max_concurrent(&self, limit: usize) {
        self.max_concurrent
            .store(limit.clamp(1, 999), Ordering::SeqCst);
        self.pump();
    }

    pub fn max_concurrent(&self) -> usize {
        self.max_concurrent.load(Ordering::SeqCst)
    }

    /// Number of downloads currently transferring (not merely queued).
    pub fn running_count(&self) -> usize {
        self.running.load(Ordering::SeqCst)
    }

    /// Starts a download using `connections` clamped to `1..=16`.
    pub fn start_download(
        &self,
        raw_url: &str,
        connections: u8,
    ) -> Result<DownloadItem, DownloadError> {
        self.start_download_named(raw_url, connections, None)
    }

    /// Starts a download with an optional preferred output file name.
    pub fn start_download_named(
        &self,
        raw_url: &str,
        connections: u8,
        preferred_name: Option<String>,
    ) -> Result<DownloadItem, DownloadError> {
        let url = raw_url.trim();
        if !(url.starts_with("http://") || url.starts_with("https://")) {
            return Err(DownloadError::InvalidUrl(url.to_string()));
        }
        let connections = connections.clamp(1, 16);
        let id = Uuid::new_v4().to_string();
        let file_name = preferred_name
            .as_deref()
            .map(|n| sanitize_filename(n.trim()))
            .unwrap_or_else(|| infer_filename(url, None));
        let file_name = unique_filename(&self.default_dir, &file_name);
        let save_path = self.default_dir.join(&file_name);

        let initial = DownloadItem {
            id: id.clone(),
            url: url.to_string(),
            file_name,
            save_path,
            total_bytes: None,
            downloaded_bytes: 0,
            speed_bps: 0,
            connections,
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
        self.order.lock().unwrap().insert(0, id.clone());
        self.pending.lock().unwrap().push_back(PendingJob {
            id,
            url: url.to_string(),
            connections,
            preferred_name,
            cancel_flag,
            item: item_arc,
        });
        self.pump();

        Ok(initial)
    }

    /// Starts queued downloads while fewer than `max_concurrent` are running.
    pub(crate) fn pump(&self) {
        let _guard = self.pump_lock.lock().unwrap();
        loop {
            let limit = self.max_concurrent.load(Ordering::SeqCst).max(1);
            if self.running.load(Ordering::SeqCst) >= limit {
                break;
            }
            let job = {
                let mut pending = self.pending.lock().unwrap();
                match pending.pop_front() {
                    Some(job) => job,
                    None => break,
                }
            };
            if job.cancel_flag.load(Ordering::Relaxed) {
                let mut guard = job.item.lock().unwrap();
                if matches!(
                    guard.status,
                    DownloadStatus::Queued | DownloadStatus::Downloading
                ) {
                    guard.status = DownloadStatus::Cancelled;
                    guard.speed_bps = 0;
                }
                continue;
            }
            if !self.tasks.lock().unwrap().contains_key(&job.id) {
                continue;
            }
            self.running.fetch_add(1, Ordering::SeqCst);
            let manager = self.clone();
            tokio::spawn(async move {
                let cancel_flag = job.cancel_flag.clone();
                let item_arc = job.item.clone();
                let res = run_download(
                    manager.client.clone(),
                    job.url,
                    manager.default_dir.clone(),
                    job.connections,
                    job.preferred_name,
                    cancel_flag.clone(),
                    item_arc.clone(),
                )
                .await;

                let (partial_path, cleanup_partial) = {
                    let mut guard = item_arc.lock().unwrap();
                    guard.speed_bps = 0;
                    let cleanup_partial;
                    if cancel_flag.load(Ordering::Relaxed) {
                        guard.status = DownloadStatus::Cancelled;
                        cleanup_partial = true;
                    } else {
                        match res {
                            Ok(()) => {
                                guard.status = DownloadStatus::Completed;
                                if let Some(total) = guard.total_bytes {
                                    guard.downloaded_bytes = total;
                                }
                                cleanup_partial = false;
                            }
                            Err(e) => {
                                guard.status = DownloadStatus::Failed;
                                guard.error = Some(e.to_string());
                                cleanup_partial = true;
                            }
                        }
                    }
                    (guard.save_path.clone(), cleanup_partial)
                };
                if cleanup_partial {
                    let _ = tokio::fs::remove_file(&partial_path).await;
                }
                manager.running.fetch_sub(1, Ordering::SeqCst);
                manager.pump();
            });
        }
    }

    /// Cancels a download if still active.
    pub fn cancel(&self, id: &str) -> Result<(), DownloadError> {
        let tasks = self.tasks.lock().unwrap();
        let task = tasks
            .get(id)
            .ok_or_else(|| DownloadError::NotFound(id.to_string()))?;
        task.cancel_flag.store(true, Ordering::Relaxed);
        let mut item = task.item.lock().unwrap();
        if matches!(
            item.status,
            DownloadStatus::Queued | DownloadStatus::Downloading
        ) {
            item.status = DownloadStatus::Cancelled;
            item.speed_bps = 0;
        }
        Ok(())
    }

    /// Removes an entry from the UI list (does not delete the downloaded file).
    pub fn remove(&self, id: &str) -> Result<(), DownloadError> {
        let mut tasks = self.tasks.lock().unwrap();
        let item = tasks
            .remove(id)
            .ok_or_else(|| DownloadError::NotFound(id.to_string()))?;
        drop(tasks);
        self.order.lock().unwrap().retain(|x| x != id);
        let active = matches!(
            item.item.lock().unwrap().status,
            DownloadStatus::Queued | DownloadStatus::Downloading
        );
        if active {
            item.cancel_flag.store(true, Ordering::Relaxed);
        }
        Ok(())
    }

    pub fn list(&self) -> Vec<DownloadItem> {
        let order = self.order.lock().unwrap();
        let tasks = self.tasks.lock().unwrap();
        order
            .iter()
            .filter_map(|id| tasks.get(id).map(|t| t.item.lock().unwrap().clone()))
            .collect()
    }

    pub fn active_count(&self) -> usize {
        let tasks = self.tasks.lock().unwrap();
        tasks
            .values()
            .filter(|t| {
                matches!(
                    t.item.lock().unwrap().status,
                    DownloadStatus::Queued | DownloadStatus::Downloading
                )
            })
            .count()
    }

    pub fn has_active(&self) -> bool {
        self.active_count() > 0
    }
}
