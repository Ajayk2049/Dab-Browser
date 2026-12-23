use crate::state::{now_unix, AppState};
use aes_gcm::aead::{rand_core::RngCore, Aead, OsRng};
use aes_gcm::{Aes256Gcm, KeyInit, Nonce};
use base64::engine::general_purpose::STANDARD as B64;
use base64::Engine;
use dab_core::{Bookmark, BrowserSettings, HistoryEntry, QuickLink, SessionTab};
use pbkdf2::pbkdf2_hmac;
use serde::{Deserialize, Serialize};
use sha2::Sha256;

const ITERATIONS: u32 = 120_000;

#[derive(Debug, Serialize, Deserialize)]
struct Envelope {
    format: String,
    version: u32,
    created_at: i64,
    encrypted: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    kdf: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    iterations: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    salt: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    nonce: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    ciphertext: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    payload: Option<BackupPayload>,
}

#[derive(Debug, Default, Serialize, Deserialize)]
struct BackupPayload {
    #[serde(skip_serializing_if = "Option::is_none")]
    bookmarks: Option<Vec<Bookmark>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    history: Option<Vec<HistoryEntry>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    settings: Option<BrowserSettings>,
    #[serde(skip_serializing_if = "Option::is_none")]
    quick_links: Option<Vec<QuickLink>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    tabs: Option<Vec<SessionTab>>,
}

fn random_bytes(len: usize) -> Result<Vec<u8>, String> {
    let mut out = vec![0u8; len];
    OsRng
        .try_fill_bytes(&mut out)
        .map_err(|e| format!("random generator failed: {e}"))?;
    Ok(out)
}

fn derive_key(password: &str, salt: &[u8]) -> [u8; 32] {
    let mut key = [0u8; 32];
    pbkdf2_hmac::<Sha256>(password.as_bytes(), salt, ITERATIONS, &mut key);
    key
}

fn encode_backup(payload: &BackupPayload, password: Option<&str>) -> Result<String, String> {
    let created_at = now_unix();
    let plain = serde_json::to_vec(payload).map_err(|e| e.to_string())?;
    let envelope = match password.filter(|p| !p.is_empty()) {
        Some(password) => {
            let salt = random_bytes(16)?;
            let nonce = random_bytes(12)?;
            let key = derive_key(password, &salt);
            let cipher = Aes256Gcm::new_from_slice(&key).map_err(|e| e.to_string())?;
            let ciphertext = cipher
                .encrypt(Nonce::from_slice(&nonce), plain.as_slice())
                .map_err(|_| "backup encryption failed".to_string())?;
            Envelope {
                format: "dabbackup".into(),
                version: 1,
                created_at,
                encrypted: true,
                kdf: Some("pbkdf2-sha256".into()),
                iterations: Some(ITERATIONS),
                salt: Some(B64.encode(&salt)),
                nonce: Some(B64.encode(&nonce)),
                ciphertext: Some(B64.encode(&ciphertext)),
                payload: None,
            }
        }
        None => Envelope {
            format: "dabbackup".into(),
            version: 1,
            created_at,
            encrypted: false,
            kdf: None,
            iterations: None,
            salt: None,
            nonce: None,
            ciphertext: None,
            payload: Some(serde_json::from_slice(&plain).map_err(|e| e.to_string())?),
        },
    };
    serde_json::to_string_pretty(&envelope).map_err(|e| e.to_string())
}

fn decode_backup(text: &str, password: Option<&str>) -> Result<BackupPayload, String> {
    let envelope: Envelope =
        serde_json::from_str(text).map_err(|e| format!("Not a valid .dabbackup file: {e}"))?;
    if envelope.format != "dabbackup" {
        return Err("Unsupported backup format".into());
    }
    if envelope.encrypted {
        let password = password
            .filter(|p| !p.is_empty())
            .ok_or_else(|| "This backup is password protected. Enter its password.".to_string())?;
        let salt = B64
            .decode(envelope.salt.as_deref().unwrap_or(""))
            .map_err(|_| "Corrupt backup salt".to_string())?;
        let nonce = B64
            .decode(envelope.nonce.as_deref().unwrap_or(""))
            .map_err(|_| "Corrupt backup nonce".to_string())?;
        let ciphertext = B64
            .decode(envelope.ciphertext.as_deref().unwrap_or(""))
            .map_err(|_| "Corrupt backup data".to_string())?;
        if nonce.len() != 12 {
            return Err("Corrupt backup nonce".into());
        }
        let key = derive_key(password, &salt);
        let cipher = Aes256Gcm::new_from_slice(&key).map_err(|e| e.to_string())?;
        let plain = cipher
            .decrypt(Nonce::from_slice(&nonce), ciphertext.as_slice())
            .map_err(|_| {
                "Could not decrypt backup. Check the password and try again.".to_string()
            })?;
        serde_json::from_slice(&plain).map_err(|e| format!("Corrupt backup contents: {e}"))
    } else {
        envelope
            .payload
            .ok_or_else(|| "Backup contains no data".to_string())
    }
}

fn selected(sections: &[String], key: &str) -> bool {
    sections.iter().any(|s| s == key)
}

pub fn export_backup(
    state: &AppState,
    sections: &[String],
    password: Option<&str>,
) -> Result<String, String> {
    let payload = BackupPayload {
        bookmarks: selected(sections, "bookmarks")
            .then(|| state.store.list_bookmarks(1_000_000).unwrap_or_default()),
        history: selected(sections, "history")
            .then(|| state.store.list_history(1_000_000).unwrap_or_default()),
        settings: selected(sections, "settings").then(|| state.settings.clone()),
        quick_links: selected(sections, "quick_links").then(|| state.settings.quick_links.clone()),
        tabs: selected(sections, "tabs").then(|| state.settings.session_tabs.clone()),
    };
    if payload.bookmarks.is_none()
        && payload.history.is_none()
        && payload.settings.is_none()
        && payload.quick_links.is_none()
        && payload.tabs.is_none()
    {
        return Err("Select at least one category to export".into());
    }
    let data = encode_backup(&payload, password)?;
    let stamp = chrono::Local::now().format("%Y%m%d-%H%M%S").to_string();
    let default_name = format!("dab-backup-{stamp}.dabbackup");
    let mut dialog = rfd::FileDialog::new()
        .add_filter("Dab Backup", &["dabbackup"])
        .set_file_name(&default_name);
    if let Some(dir) = dirs::download_dir() {
        dialog = dialog.set_directory(dir);
    }
    let Some(path) = dialog.save_file() else {
        return Err(String::new());
    };
    std::fs::write(&path, data).map_err(|e| format!("Could not save backup: {e}"))?;
    Ok(path.to_string_lossy().to_string())
}

pub fn import_backup(
    state: &mut AppState,
    password: Option<&str>,
    path_override: Option<&str>,
) -> Result<String, String> {
    let path = match path_override.filter(|p| !p.trim().is_empty()) {
        Some(raw) => std::path::PathBuf::from(raw.trim()),
        None => {
            let mut dialog = rfd::FileDialog::new().add_filter("Dab Backup", &["dabbackup"]);
            if let Some(dir) = dirs::download_dir() {
                dialog = dialog.set_directory(dir);
            }
            dialog.pick_file().ok_or_else(String::new)?
        }
    };
    let text =
        std::fs::read_to_string(&path).map_err(|e| format!("Could not read backup file: {e}"))?;
    let payload = decode_backup(&text, password)?;
    let mut summary = Vec::new();
    if let Some(bookmarks) = payload.bookmarks {
        let count = bookmarks.len();
        state
            .store
            .replace_bookmarks(&bookmarks)
            .map_err(|e| e.to_string())?;
        summary.push(format!("{count} bookmarks"));
    }
    if let Some(history) = payload.history {
        let count = history.len();
        state
            .store
            .replace_history(&history)
            .map_err(|e| e.to_string())?;
        summary.push(format!("{count} history entries"));
    }
    if let Some(settings) = payload.settings {
        let tabs = state.settings.session_tabs.clone();
        state.settings = settings;
        if payload.tabs.is_none() && !tabs.is_empty() {
            state.settings.session_tabs = tabs;
        }
        summary.push("settings".into());
    }
    if let Some(links) = payload.quick_links {
        summary.push(format!("{} quick links", links.len()));
        state.settings.quick_links = links;
    }
    if let Some(tabs) = payload.tabs {
        summary.push(format!("{} saved tabs", tabs.len()));
        state.settings.session_tabs = tabs;
    }
    state
        .store
        .save_settings(&state.settings)
        .map_err(|e| e.to_string())?;
    state.apply_zoom();
    state
        .downloader
        .set_max_concurrent(state.settings.download_max_concurrent as usize);
    if summary.is_empty() {
        Ok("Backup contained no restorable sections".into())
    } else {
        Ok(format!("Restored {}", summary.join(", ")))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trips_plain_and_encrypted_backups() {
        let payload = BackupPayload {
            bookmarks: Some(vec![Bookmark::new(
                "A",
                "https://a.test",
                "Bookmarks",
                None,
            )]),
            history: Some(vec![HistoryEntry::new("A", "https://a.test", 1, 1, None)]),
            settings: Some(BrowserSettings::default()),
            quick_links: Some(QuickLink::defaults()),
            tabs: Some(vec![SessionTab {
                url: "https://a.test".into(),
                title: "A".into(),
                last_active_at: 1,
            }]),
        };
        let plain = encode_backup(&payload, None).unwrap();
        let decoded = decode_backup(&plain, None).unwrap();
        assert_eq!(decoded.bookmarks.unwrap().len(), 1);
        assert_eq!(decoded.history.unwrap().len(), 1);

        let encrypted = encode_backup(&payload, Some("hunter2")).unwrap();
        assert!(decode_backup(&encrypted, None).is_err());
        assert!(decode_backup(&encrypted, Some("wrong")).is_err());
        let decoded = decode_backup(&encrypted, Some("hunter2")).unwrap();
        assert_eq!(decoded.tabs.unwrap()[0].url, "https://a.test");
    }
}
