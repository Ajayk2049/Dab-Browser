pub mod chromium;
pub mod detect;
pub mod firefox;
pub mod html;

pub use detect::{detect_installed_browsers, BrowserKind, DetectedBrowser};
pub use html::parse_netscape_html;

use dab_core::{DabStore, ImportSummary, StorageError};
use std::path::{Path, PathBuf};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum ImportError {
    #[error("io error: {0}")]
    Io(#[from] std::io::Error),
    #[error("json error: {0}")]
    Json(#[from] serde_json::Error),
    #[error("sqlite error: {0}")]
    Sqlite(#[from] rusqlite::Error),
    #[error("storage error: {0}")]
    Storage(#[from] StorageError),
}

pub(crate) fn copy_db_to_temp(src: &Path, label: &str) -> Result<PathBuf, std::io::Error> {
    let temp = std::env::temp_dir().join(format!("dab_{label}_{}.sqlite", std::process::id()));
    std::fs::copy(src, &temp)?;
    Ok(temp)
}

/// Imports bookmarks and/or history from a detected browser profile into `DabStore`.
/// Source databases are copied to a temp file first so running browsers do not lock us out.
pub fn import_from_browser(
    store: &DabStore,
    browser: &DetectedBrowser,
    import_bookmarks: bool,
    import_history: bool,
    history_limit: usize,
) -> Result<ImportSummary, ImportError> {
    let mut summary = ImportSummary {
        source_name: format!("{} ({})", browser.name, browser.profile_name),
        ..Default::default()
    };

    if browser.kind.is_chromium() {
        if import_bookmarks {
            let bm_path = browser.profile_path.join("Bookmarks");
            if bm_path.is_file() {
                match chromium::read_chromium_bookmarks(&bm_path, &browser.name) {
                    Ok(items) => {
                        let (imp, skip) = store.insert_bookmarks_dedup(&items)?;
                        summary.bookmarks_imported = imp;
                        summary.bookmarks_skipped = skip;
                    }
                    Err(e) => summary.warnings.push(format!("Bookmarks: {e}")),
                }
            }
        }
        if import_history {
            let hist_path = browser.profile_path.join("History");
            if hist_path.is_file() {
                match chromium::read_chromium_history(&hist_path, &browser.name, history_limit) {
                    Ok(items) => {
                        let (imp, skip) = store.insert_history_dedup(&items)?;
                        summary.history_imported = imp;
                        summary.history_skipped = skip;
                    }
                    Err(e) => summary.warnings.push(format!("History: {e}")),
                }
            }
        }
    } else {
        let places = browser.profile_path.join("places.sqlite");
        if places.is_file() {
            if import_bookmarks {
                match firefox::read_firefox_bookmarks(&places, &browser.name) {
                    Ok(items) => {
                        let (imp, skip) = store.insert_bookmarks_dedup(&items)?;
                        summary.bookmarks_imported = imp;
                        summary.bookmarks_skipped = skip;
                    }
                    Err(e) => summary.warnings.push(format!("Bookmarks: {e}")),
                }
            }
            if import_history {
                match firefox::read_firefox_history(&places, &browser.name, history_limit) {
                    Ok(items) => {
                        let (imp, skip) = store.insert_history_dedup(&items)?;
                        summary.history_imported = imp;
                        summary.history_skipped = skip;
                    }
                    Err(e) => summary.warnings.push(format!("History: {e}")),
                }
            }
        }
    }

    Ok(summary)
}
