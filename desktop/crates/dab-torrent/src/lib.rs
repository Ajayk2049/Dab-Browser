mod files;
pub mod models;
mod persistence;

pub use models::{TorrentError, TorrentFileEntry, TorrentInspection, TorrentItem, TorrentStatus};

use librqbit::{AddTorrent, AddTorrentOptions, Session, SessionOptions, SessionPersistenceConfig};
use persistence::PersistedTorrent;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use tokio::sync::OnceCell;
use uuid::Uuid;

/// `librqbit` reports `Speed.mbps` in **MiB/s** (`1_048_576` B/s), not decimal MB/s.
const MIB_BYTES: f64 = 1_048_576.0;

struct TrackedTorrent {
    rqbit_id: Option<usize>,
    paused: bool,
    item: TorrentItem,
}

/// Async BitTorrent manager powered by `librqbit` with built-in JSON session
/// persistence, file listing/selection, and delete-files support.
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
        let persisted = persistence::load_tracked();
        let mut items = HashMap::new();
        let mut order = Vec::new();
        for p in persisted {
            order.push(p.id.clone());
            items.insert(
                p.id.clone(),
                TrackedTorrent {
                    rqbit_id: p.rqbit_id,
                    paused: p.paused,
                    item: TorrentItem {
                        id: p.id,
                        name: p.name,
                        source: p.source,
                        save_dir: p.save_dir,
                        total_bytes: 0,
                        downloaded_bytes: 0,
                        download_bps: 0,
                        upload_bps: 0,
                        peers: 0,
                        status: if p.paused {
                            TorrentStatus::Paused
                        } else {
                            TorrentStatus::Initializing
                        },
                        error: None,
                    },
                },
            );
        }
        Self {
            output_dir,
            session: Arc::new(OnceCell::new()),
            items: Arc::new(Mutex::new(items)),
            order: Arc::new(Mutex::new(order)),
        }
    }

    pub fn output_dir(&self) -> &Path {
        &self.output_dir
    }

    /// Starts the session immediately only if persisted torrents exist.
    pub fn restore_if_needed(&self) {
        if persistence::has_persisted_state() {
            let mgr = self.clone();
            tokio::spawn(async move {
                let _ = mgr.get_session().await;
            });
        }
    }

    async fn get_session(&self) -> Result<Arc<Session>, TorrentError> {
        let dir = self.output_dir.clone();
        self.session
            .get_or_try_init(|| async move {
                let pdir = persistence::session_dir();
                tokio::fs::create_dir_all(&dir).await?;
                tokio::fs::create_dir_all(&pdir).await?;
                let opts = SessionOptions {
                    persistence: Some(SessionPersistenceConfig::Json { folder: Some(pdir) }),
                    ..Default::default()
                };
                Session::new_with_opts(dir, opts)
                    .await
                    .map_err(|e| TorrentError::Session(e.to_string()))
            })
            .await
            .cloned()
    }

    fn persist(&self) {
        let order = self.order.lock().unwrap().clone();
        let items = self.items.lock().unwrap();
        let out: Vec<PersistedTorrent> = order
            .iter()
            .filter_map(|id| {
                let e = items.get(id)?;
                Some(PersistedTorrent {
                    id: e.item.id.clone(),
                    name: e.item.name.clone(),
                    source: e.item.source.clone(),
                    save_dir: e.item.save_dir.clone(),
                    paused: e.paused,
                    rqbit_id: e.rqbit_id,
                })
            })
            .collect();
        drop(items);
        persistence::save_tracked(&out);
    }

    /// Inspects a magnet link, `.torrent` URL, or local `.torrent` path without
    /// adding or starting it. Times out after 25s if magnet metadata is slow.
    pub async fn inspect_source(&self, raw_source: &str) -> Result<TorrentInspection, TorrentError> {
        let source = raw_source.trim();
        let is_remote = source.starts_with("magnet:?")
            || source.starts_with("http://")
            || source.starts_with("https://");
        if !(is_remote || Path::new(source).is_file()) {
            return Err(TorrentError::InvalidSource(source.to_string()));
        }
        let session = self.get_session().await?;
        tokio::time::timeout(std::time::Duration::from_secs(25), files::inspect(&session, source))
            .await
            .map_err(|_| TorrentError::Session("metadata lookup timed out".into()))?
    }

    /// Accepts a magnet link, a direct `.torrent` URL, or a local `.torrent` path.
    pub fn add_magnet(&self, raw_source: &str) -> Result<TorrentItem, TorrentError> {
        self.add_magnet_with_files(raw_source, None)
    }

    /// Same as `add_magnet`, optionally restricting the download to `only_files`.
    pub fn add_magnet_with_files(
        &self,
        raw_source: &str,
        only_files: Option<Vec<usize>>,
    ) -> Result<TorrentItem, TorrentError> {
        let source = raw_source.trim();
        let is_remote = source.starts_with("magnet:?")
            || source.starts_with("http://")
            || source.starts_with("https://");
        if !(is_remote || Path::new(source).is_file()) {
            return Err(TorrentError::InvalidSource(source.to_string()));
        }

        let id = Uuid::new_v4().to_string();
        let initial = TorrentItem {
            id: id.clone(),
            name: infer_torrent_label(source),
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
            TrackedTorrent { rqbit_id: None, paused: false, item: initial.clone() },
        );
        self.order.lock().unwrap().insert(0, id.clone());
        self.persist();

        let (manager, source_owned) = (self.clone(), source.to_string());
        tokio::spawn(async move {
            if let Err(err) = manager.start_inner(&id, &source_owned, only_files).await {
                if let Some(entry) = manager.items.lock().unwrap().get_mut(&id) {
                    entry.item.status = TorrentStatus::Error;
                    entry.item.error = Some(err.to_string());
                }
            }
        });
        Ok(initial)
    }

    async fn start_inner(
        &self,
        id: &str,
        source: &str,
        only_files: Option<Vec<usize>>,
    ) -> Result<(), TorrentError> {
        let session = self.get_session().await?;
        let add = if source.starts_with("magnet:?")
            || source.starts_with("http://")
            || source.starts_with("https://")
        {
            AddTorrent::from_url(source)
        } else {
            AddTorrent::from_bytes(tokio::fs::read(source).await?)
        };
        let opts = AddTorrentOptions {
            only_files,
            overwrite: true,
            ..Default::default()
        };
        let handle = session
            .add_torrent(add, Some(opts))
            .await
            .map_err(|e| TorrentError::Session(e.to_string()))?
            .into_handle()
            .ok_or_else(|| TorrentError::Session("torrent metadata only".to_string()))?;
        let rqbit_id = handle.id();
        let paused = {
            let mut items = self.items.lock().unwrap();
            items.get_mut(id).map_or(false, |entry| {
                entry.rqbit_id = Some(rqbit_id);
                entry.paused
            })
        };
        self.persist();
        if paused {
            let _ = session.pause(&handle).await;
        }
        Ok(())
    }

    pub fn toggle_pause(&self, id: &str) -> Result<bool, TorrentError> {
        let (paused, rqbit_id) = {
            let mut items = self.items.lock().unwrap();
            let entry = items.get_mut(id).ok_or_else(|| TorrentError::NotFound(id.to_string()))?;
            entry.paused = !entry.paused;
            (entry.paused, entry.rqbit_id)
        };
        self.persist();
        if let (Some(session), Some(rid)) = (self.session.get().cloned(), rqbit_id) {
            tokio::spawn(async move {
                if let Some(handle) = session.get(rid.into()) {
                    let _ = if paused { session.pause(&handle).await } else { session.unpause(&handle).await };
                }
            });
        }
        Ok(paused)
    }

    /// Removes a torrent from the list; when `delete_files` is true, also deletes
    /// its downloaded files from disk.
    pub fn remove(&self, id: &str, delete_files: bool) -> Result<(), TorrentError> {
        let removed = self.items.lock().unwrap().remove(id).ok_or_else(|| TorrentError::NotFound(id.to_string()))?;
        self.order.lock().unwrap().retain(|x| x != id);
        self.persist();
        if let (Some(session), Some(rqbit_id)) = (self.session.get().cloned(), removed.rqbit_id) {
            tokio::spawn(async move {
                let _ = session.delete(rqbit_id.into(), delete_files).await;
            });
        }
        Ok(())
    }

    pub fn list_files(&self, id: &str) -> Result<Vec<TorrentFileEntry>, TorrentError> {
        let (rid, save_dir) = self.lookup_handle_info(id)?;
        let session = self.session.get().ok_or_else(|| TorrentError::Session("session not initialized".into()))?;
        files::list_files(session, rid, &save_dir)
    }

    pub fn set_selected_files(&self, id: &str, indices: Vec<usize>) -> Result<(), TorrentError> {
        let (rid, _) = self.lookup_handle_info(id)?;
        let session = self.session.get().cloned().ok_or_else(|| TorrentError::Session("session not initialized".into()))?;
        tokio::spawn(async move { let _ = files::set_selected_files(&session, rid, &indices).await; });
        Ok(())
    }

    pub fn get_file_path(&self, id: &str, file_index: usize) -> Result<PathBuf, TorrentError> {
        let (rid, save_dir) = self.lookup_handle_info(id)?;
        let session = self.session.get().ok_or_else(|| TorrentError::Session("session not initialized".into()))?;
        files::file_path(session, rid, &save_dir, file_index)
    }

    fn lookup_handle_info(&self, id: &str) -> Result<(usize, PathBuf), TorrentError> {
        let items = self.items.lock().unwrap();
        let e = items.get(id).ok_or_else(|| TorrentError::NotFound(id.to_string()))?;
        Ok((e.rqbit_id.ok_or_else(|| TorrentError::Session("metadata pending".into()))?, e.item.save_dir.clone()))
    }

    pub fn list(&self) -> Vec<TorrentItem> {
        let session = self.session.get();
        let order = self.order.lock().unwrap().clone();
        let mut items = self.items.lock().unwrap();
        order.iter().filter_map(|id| {
            let entry = items.get_mut(id)?;
            if let (Some(sess), Some(rid)) = (session, entry.rqbit_id) {
                if let Some(handle) = sess.get(rid.into()) {
                    let stats = handle.stats();
                    entry.item.total_bytes = stats.total_bytes;
                    entry.item.downloaded_bytes = stats.progress_bytes;
                    if let Ok(Some(name)) = handle.with_metadata(|m| m.name.clone()) {
                        if !name.is_empty() { entry.item.name = name; }
                    }
                    if entry.paused {
                        entry.item.status = TorrentStatus::Paused;
                        entry.item.download_bps = 0;
                        entry.item.upload_bps = 0;
                    } else {
                        entry.item.status = if stats.finished { TorrentStatus::Seeding } else { TorrentStatus::Downloading };
                        if let Some(live) = stats.live {
                            entry.item.download_bps = (live.download_speed.mbps * MIB_BYTES) as u64;
                            entry.item.upload_bps = (live.upload_speed.mbps * MIB_BYTES) as u64;
                            entry.item.peers = live.snapshot.peer_stats.live;
                        }
                    }
                }
            }
            Some(entry.item.clone())
        }).collect()
    }

    pub fn has_active(&self) -> bool {
        self.list().iter().any(|t| matches!(t.status, TorrentStatus::Initializing | TorrentStatus::Downloading))
    }
}

fn infer_torrent_label(source: &str) -> String {
    if let Some(pos) = source.find("dn=") {
        let raw = source[pos + 3..].split('&').next().unwrap_or("");
        if !raw.is_empty() {
            return raw.replace('+', " ").replace("%20", " ").replace("%28", "(").replace("%29", ")");
        }
    }
    let without_query = source.split(['?', '#']).next().unwrap_or(source);
    Path::new(without_query).file_name().and_then(|s| s.to_str())
        .map(|s| s.trim_end_matches(".torrent").to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "Torrent".to_string())
}
