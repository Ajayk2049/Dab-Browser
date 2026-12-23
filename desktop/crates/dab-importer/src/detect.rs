use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum BrowserKind {
    Chrome,
    Edge,
    Brave,
    Vivaldi,
    Opera,
    OperaGx,
    Firefox,
    LibreWolf,
    Waterfox,
}

impl BrowserKind {
    pub fn display_name(&self) -> &'static str {
        match self {
            Self::Chrome => "Google Chrome",
            Self::Edge => "Microsoft Edge",
            Self::Brave => "Brave",
            Self::Vivaldi => "Vivaldi",
            Self::Opera => "Opera",
            Self::OperaGx => "Opera GX",
            Self::Firefox => "Mozilla Firefox",
            Self::LibreWolf => "LibreWolf",
            Self::Waterfox => "Waterfox",
        }
    }

    pub fn is_chromium(&self) -> bool {
        matches!(
            self,
            Self::Chrome | Self::Edge | Self::Brave | Self::Vivaldi | Self::Opera | Self::OperaGx
        )
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DetectedBrowser {
    pub id: String,
    pub kind: BrowserKind,
    pub name: String,
    pub profile_name: String,
    pub profile_path: PathBuf,
    pub has_bookmarks: bool,
    pub has_history: bool,
}

/// Scans standard Windows `%LOCALAPPDATA%` and `%APPDATA%` locations for
/// installed Chromium- and Firefox-based browser profiles.
pub fn detect_installed_browsers() -> Vec<DetectedBrowser> {
    let mut found = Vec::new();
    let local = dirs::data_local_dir();
    let roaming = dirs::data_dir();

    if let Some(local) = local.as_ref() {
        let chromium_roots = [
            (BrowserKind::Chrome, local.join("Google/Chrome/User Data")),
            (BrowserKind::Edge, local.join("Microsoft/Edge/User Data")),
            (
                BrowserKind::Brave,
                local.join("BraveSoftware/Brave-Browser/User Data"),
            ),
            (BrowserKind::Vivaldi, local.join("Vivaldi/User Data")),
        ];
        for (kind, root) in chromium_roots {
            scan_chromium_root(kind, &root, &mut found);
        }
    }

    if let Some(roaming) = roaming.as_ref() {
        let opera_roots = [
            (
                BrowserKind::Opera,
                roaming.join("Opera Software/Opera Stable"),
            ),
            (
                BrowserKind::OperaGx,
                roaming.join("Opera Software/Opera GX Stable"),
            ),
        ];
        for (kind, root) in opera_roots {
            if root.is_dir() {
                push_chromium_profile(kind, "Default", &root, &mut found);
            }
        }

        let gecko_roots = [
            (
                BrowserKind::Firefox,
                roaming.join("Mozilla/Firefox/Profiles"),
            ),
            (BrowserKind::LibreWolf, roaming.join("librewolf/Profiles")),
            (BrowserKind::Waterfox, roaming.join("Waterfox/Profiles")),
        ];
        for (kind, root) in gecko_roots {
            scan_gecko_root(kind, &root, &mut found);
        }
    }

    found
}

fn scan_chromium_root(kind: BrowserKind, root: &PathBuf, out: &mut Vec<DetectedBrowser>) {
    if !root.is_dir() {
        return;
    }
    let Ok(entries) = std::fs::read_dir(root) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if !path.is_dir() {
            continue;
        }
        let name = entry.file_name().to_string_lossy().to_string();
        if name == "Default" || name.starts_with("Profile ") {
            push_chromium_profile(kind, &name, &path, out);
        }
    }
}

fn push_chromium_profile(
    kind: BrowserKind,
    profile_name: &str,
    path: &PathBuf,
    out: &mut Vec<DetectedBrowser>,
) {
    let has_bookmarks = path.join("Bookmarks").is_file();
    let has_history = path.join("History").is_file();
    if has_bookmarks || has_history {
        out.push(DetectedBrowser {
            id: format!("{:?}:{profile_name}", kind).to_lowercase(),
            kind,
            name: kind.display_name().to_string(),
            profile_name: profile_name.to_string(),
            profile_path: path.clone(),
            has_bookmarks,
            has_history,
        });
    }
}

fn scan_gecko_root(kind: BrowserKind, root: &PathBuf, out: &mut Vec<DetectedBrowser>) {
    if !root.is_dir() {
        return;
    }
    let Ok(entries) = std::fs::read_dir(root) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if !path.is_dir() {
            continue;
        }
        let places = path.join("places.sqlite");
        if places.is_file() {
            let profile_name = entry.file_name().to_string_lossy().to_string();
            out.push(DetectedBrowser {
                id: format!("{:?}:{profile_name}", kind).to_lowercase(),
                kind,
                name: kind.display_name().to_string(),
                profile_name,
                profile_path: path,
                has_bookmarks: true,
                has_history: true,
            });
        }
    }
}
