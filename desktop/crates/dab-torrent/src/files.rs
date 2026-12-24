use crate::models::{TorrentError, TorrentFileEntry, TorrentInspection};
use librqbit::{AddTorrent, AddTorrentOptions, AddTorrentResponse, Session};
use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::Arc;

/// Inspects a magnet link, `.torrent` URL, or local `.torrent` path using
/// `list_only: true` without starting or allocating any download.
pub(crate) async fn inspect(
    session: &Arc<Session>,
    source: &str,
) -> Result<TorrentInspection, TorrentError> {
    let add = if source.starts_with("magnet:?")
        || source.starts_with("http://")
        || source.starts_with("https://")
    {
        AddTorrent::from_url(source)
    } else {
        AddTorrent::from_bytes(tokio::fs::read(source).await?)
    };
    let opts = AddTorrentOptions {
        list_only: true,
        ..Default::default()
    };
    let resp = session
        .add_torrent(add, Some(opts))
        .await
        .map_err(|e| TorrentError::Session(e.to_string()))?;

    let AddTorrentResponse::ListOnly(list) = resp else {
        return Err(TorrentError::Session("unexpected inspect response".into()));
    };
    let name = list
        .info
        .name
        .as_ref()
        .map(|b| String::from_utf8_lossy(b.as_ref()).to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "Torrent".to_string());

    let mut total_bytes = 0u64;
    let mut files = Vec::new();
    let iter = list
        .info
        .iter_file_details()
        .map_err(|e| TorrentError::Session(e.to_string()))?;
    for (index, details) in iter.enumerate() {
        let rel = details
            .filename
            .to_pathbuf()
            .unwrap_or_else(|_| PathBuf::from(format!("file_{index}")));
        let file_name = rel
            .file_name()
            .and_then(|s| s.to_str())
            .map(str::to_string)
            .unwrap_or_else(|| rel.to_string_lossy().to_string());
        total_bytes = total_bytes.saturating_add(details.len);
        files.push(TorrentFileEntry {
            index,
            name: file_name,
            path: rel,
            size_bytes: details.len,
            downloaded_bytes: 0,
            selected: true,
        });
    }

    Ok(TorrentInspection {
        name,
        total_bytes,
        files,
    })
}

/// Returns per-file metadata, progress, and selection state for a live torrent.
pub(crate) fn list_files(
    session: &Arc<Session>,
    rqbit_id: usize,
    save_dir: &Path,
) -> Result<Vec<TorrentFileEntry>, TorrentError> {
    let handle = session
        .get(rqbit_id.into())
        .ok_or_else(|| TorrentError::NotFound(format!("rqbit id {rqbit_id}")))?;
    let stats = handle.stats();
    let selected_set: Option<HashSet<usize>> =
        handle.only_files().map(|v| v.into_iter().collect());

    let files = handle
        .with_metadata(|meta| {
            meta.file_infos
                .iter()
                .enumerate()
                .map(|(index, info)| {
                    let rel = info.relative_filename.clone();
                    let name = rel
                        .file_name()
                        .and_then(|s| s.to_str())
                        .map(str::to_string)
                        .unwrap_or_else(|| rel.to_string_lossy().to_string());
                    let downloaded_bytes = stats.file_progress.get(index).copied().unwrap_or(0);
                    let selected = selected_set
                        .as_ref()
                        .map(|s| s.contains(&index))
                        .unwrap_or(true);
                    TorrentFileEntry {
                        index,
                        name,
                        path: save_dir.join(&rel),
                        size_bytes: info.len,
                        downloaded_bytes,
                        selected,
                    }
                })
                .collect::<Vec<_>>()
        })
        .map_err(|e| TorrentError::Session(format!("metadata unavailable: {e}")))?;

    Ok(files)
}

/// Updates which file indices should be downloaded for a live torrent.
pub(crate) async fn set_selected_files(
    session: &Arc<Session>,
    rqbit_id: usize,
    indices: &[usize],
) -> Result<(), TorrentError> {
    let handle = session
        .get(rqbit_id.into())
        .ok_or_else(|| TorrentError::NotFound(format!("rqbit id {rqbit_id}")))?;
    let set: HashSet<usize> = indices.iter().copied().collect();
    session
        .update_only_files(&handle, &set)
        .await
        .map_err(|e| TorrentError::Session(e.to_string()))
}

/// Resolves the full on-disk path for a single file inside a torrent.
pub(crate) fn file_path(
    session: &Arc<Session>,
    rqbit_id: usize,
    save_dir: &Path,
    file_index: usize,
) -> Result<PathBuf, TorrentError> {
    let handle = session
        .get(rqbit_id.into())
        .ok_or_else(|| TorrentError::NotFound(format!("rqbit id {rqbit_id}")))?;
    handle
        .with_metadata(|meta| {
            meta.file_infos
                .get(file_index)
                .map(|info| save_dir.join(&info.relative_filename))
        })
        .map_err(|e| TorrentError::Session(format!("metadata unavailable: {e}")))?
        .ok_or_else(|| TorrentError::NotFound(format!("file index {file_index}")))
}
