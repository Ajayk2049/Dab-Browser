pub mod models;

pub use models::{TorrentError, TorrentItem, TorrentStatus};

use librqbit::{AddTorrent, Session, SessionOptions};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use tokio::sync::OnceCell;
use uuid::Uuid;

struct TrackedTorrent {
    rqbit_id: Option<usize>,
    paused: bool,
    item: TorrentItem,
}

/// Async BitTorrent manager powered by `librqbit`.
/// Initializes its network session lazily on the first torrent added so startup stays instant.
#[derive(Clone)]
pub struct TorrentManager {
    output_dir: PathBuf,
    session: Arc<OnceCell<Arc<Session>>>,
    items: Arc<Mutex<HashMap<String, TrackedTorrent>>>,
    order: Arc<Mutex<Vec<String>>>,
}

impl TorrentManager {
    pub fn new_default() -> Self {
        let output_dir = dirs::download_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join("DabBrowser")
            .join("Torrents");
        let _ = std::fs::create_dir_all(&output_dir);
        Self::new(output_dir)
    }

    pub fn new(output_dir: PathBuf) -> Self {
        Self {
            output_dir,
            session: Arc::new(OnceCell::new()),
            items: Arc::new(Mutex::new(HashMap::new())),
            order: Arc::new(Mutex::new(Vec::new())),
        }
    }

    pub fn output_dir(&self) -> &Path {
        &self.output_dir
    }

    async fn get_session(&self) -> Result<Arc<Session>, TorrentError> {
        let dir = self.output_dir.clone();
        self.session
            .get_or_try_init(|| async move {
                tokio::fs::create_dir_all(&dir).await?;
                Session::new_with_opts(dir, SessionOptions::default())
                    .await
                    .map_err(|e| TorrentError::Session(e.to_string()))
            })
            .await
            .cloned()
    }

    /// Accepts a magnet link, a direct `.torrent` URL, or a local `.torrent` path.
    pub fn add_magnet(&self, raw_source: &str) -> Result<TorrentItem, TorrentError> {
        let source = raw_source.trim();
        let is_remote = source.starts_with("magnet:?")
            || source.starts_with("http://")
            || source.starts_with("https://");
        if !(is_remote || Path::new(source).is_file()) {
            return Err(TorrentError::InvalidSource(source.to_string()));
        }

        let id = Uuid::new_v4().to_string();
        let display_name = infer_torrent_label(source);
        let initial = TorrentItem {
            id: id.clone(),
            name: display_name,
            source: source.to_string(),
            save_dir: self.output_dir.clone(),
            total_bytes: 0,
            downloaded_bytes: 0,
            download_bps: 0,
            upload_bps: 0,
            peers: 0,
            status: TorrentStatus::Initializing,
            error: None,
        };

        self.items.lock().unwrap().insert(
            id.clone(),
            TrackedTorrent {
                rqbit_id: None,
                paused: false,
                item: initial.clone(),
            },
        );
        self.order.lock().unwrap().insert(0, id.clone());

        let manager = self.clone();
        let source_owned = source.to_string();
        tokio::spawn(async move {
            let res = manager.start_inner(&id, &source_owned).await;
            if let Err(err) = res {
                if let Some(entry) = manager.items.lock().unwrap().get_mut(&id) {
                    entry.item.status = TorrentStatus::Error;
                    entry.item.error = Some(err.to_string());
                }
            }
        });

        Ok(initial)
    }

    async fn start_inner(&self, id: &str, source: &str) -> Result<(), TorrentError> {
        let session = self.get_session().await?;
        let add = if source.starts_with("magnet:?")
            || source.starts_with("http://")
            || source.starts_with("https://")
        {
            AddTorrent::from_url(source)
        } else {
            let bytes = tokio::fs::read(source).await?;
            AddTorrent::from_bytes(bytes)
        };

        let resp = session
            .add_torrent(add, None)
            .await
            .map_err(|e| TorrentError::Session(e.to_string()))?;

        let handle = resp
            .into_handle()
            .ok_or_else(|| TorrentError::Session("torrent metadata only".to_string()))?;
        let rqbit_id = handle.id();
        let paused = {
            let mut items = self.items.lock().unwrap();
            if let Some(entry) = items.get_mut(id) {
                entry.rqbit_id = Some(rqbit_id);
                entry.paused
            } else {
                false
            }
        };
        if paused {
            let _ = session.pause(&handle).await;
        }
        Ok(())
    }

    /// Pauses or resumes a torrent. Returns the new paused state.
    pub fn toggle_pause(&self, id: &str) -> Result<bool, TorrentError> {
        let (paused, rqbit_id) = {
            let mut items = self.items.lock().unwrap();
            let entry = items
                .get_mut(id)
                .ok_or_else(|| TorrentError::NotFound(id.to_string()))?;
            entry.paused = !entry.paused;
            (entry.paused, entry.rqbit_id)
        };

        if let (Some(session), Some(rid)) = (self.session.get().cloned(), rqbit_id) {
            tokio::spawn(async move {
                if let Some(handle) = session.get(rid.into()) {
                    if paused {
                        let _ = session.pause(&handle).await;
                    } else {
                        let _ = session.unpause(&handle).await;
                    }
                }
            });
        }
        Ok(paused)
    }

    pub fn remove(&self, id: &str) -> Result<(), TorrentError> {
        let removed = self
            .items
            .lock()
            .unwrap()
            .remove(id)
            .ok_or_else(|| TorrentError::NotFound(id.to_string()))?;
        self.order.lock().unwrap().retain(|x| x != id);

        if let (Some(session), Some(rqbit_id)) = (self.session.get().cloned(), removed.rqbit_id) {
            tokio::spawn(async move {
                let _ = session.delete(rqbit_id.into(), false).await;
            });
        }
        Ok(())
    }

    pub fn list(&self) -> Vec<TorrentItem> {
        let session = self.session.get();
        let order = self.order.lock().unwrap().clone();
        let mut items = self.items.lock().unwrap();
        order
            .iter()
            .filter_map(|id| {
                let entry = items.get_mut(id)?;
                if let (Some(sess), Some(rid)) = (session, entry.rqbit_id) {
                    if let Some(handle) = sess.get(rid.into()) {
                        let stats = handle.stats();
                        entry.item.total_bytes = stats.total_bytes;
                        entry.item.downloaded_bytes = stats.progress_bytes;
                        if entry.paused {
                            entry.item.status = TorrentStatus::Paused;
                            entry.item.download_bps = 0;
                            entry.item.upload_bps = 0;
                        } else {
                            entry.item.status = if stats.finished {
                                TorrentStatus::Seeding
                            } else {
                                TorrentStatus::Downloading
                            };
                            if let Some(live) = stats.live {
                                entry.item.download_bps =
                                    (live.download_speed.mbps * 1_000_000.0) as u64;
                                entry.item.upload_bps =
                                    (live.upload_speed.mbps * 1_000_000.0) as u64;
                                entry.item.peers = live.snapshot.peer_stats.live;
                            }
                        }
                    }
                }
                Some(entry.item.clone())
            })
            .collect()
    }

    pub fn has_active(&self) -> bool {
        self.list().iter().any(|t| {
            matches!(
                t.status,
                TorrentStatus::Initializing | TorrentStatus::Downloading
            )
        })
    }
}

fn infer_torrent_label(source: &str) -> String {
    if let Some(pos) = source.find("dn=") {
        let rest = &source[pos + 3..];
        let raw = rest.split('&').next().unwrap_or(rest);
        if !raw.is_empty() {
            let decoded = raw
                .replace('+', " ")
                .replace("%20", " ")
                .replace("%28", "(")
                .replace("%29", ")");
            return decoded;
        }
    }
    let without_query = source.split(['?', '#']).next().unwrap_or(source);
    Path::new(without_query)
        .file_name()
        .and_then(|s| s.to_str())
        .map(|s| s.trim_end_matches(".torrent").to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "Torrent".to_string())
}
