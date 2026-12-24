use serde::{Deserialize, Serialize};
use std::path::PathBuf;

/// Lightweight metadata sidecar kept alongside `librqbit`'s native JSON session
/// folder so display IDs, original sources, and paused flags survive restarts.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub(crate) struct PersistedTorrent {
    pub id: String,
    pub name: String,
    pub source: String,
    pub save_dir: PathBuf,
    pub paused: bool,
    pub rqbit_id: Option<usize>,
}

pub(crate) fn base_dir() -> PathBuf {
    dirs::data_local_dir()
        .unwrap_or_else(std::env::temp_dir)
        .join("DabBrowser")
}

/// Directory used by `librqbit::SessionPersistenceConfig::Json`.
pub(crate) fn session_dir() -> PathBuf {
    base_dir().join("torrent_session")
}

fn meta_path() -> PathBuf {
    base_dir().join("torrents_meta.json")
}

pub(crate) fn load_tracked() -> Vec<PersistedTorrent> {
    let path = meta_path();
    let Ok(raw) = std::fs::read_to_string(path) else {
        return Vec::new();
    };
    serde_json::from_str(&raw).unwrap_or_default()
}

pub(crate) fn save_tracked(entries: &[PersistedTorrent]) {
    let path = meta_path();
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    if let Ok(json) = serde_json::to_string_pretty(entries) {
        let _ = std::fs::write(path, json);
    }
}

pub(crate) fn has_persisted_state() -> bool {
    !load_tracked().is_empty()
}
