mod dispatch;
mod dispatch_downloads;
mod dispatch_tabs;
mod download_ops;
mod events;
mod helpers;
mod settings_ops;
mod tab_ops;

pub use dispatch::handle_command;
pub use events::handle_app_event;
pub use helpers::{is_external_scheme, toast};
pub(crate) use helpers::{dedupe_quick_links, same_page_url};
pub use settings_ops::{apply_color_scheme_to_tabs, apply_prefs_to_tabs};

use serde::Deserialize;

fn default_true() -> bool {
    true
}

#[derive(Debug, Deserialize)]
#[serde(tag = "cmd", rename_all = "snake_case")]
pub enum IpcCommand {
    Ready,
    Navigate {
        url: String,
    },
    Back,
    Forward,
    Reload,
    Home,
    NewTab {
        is_private: bool,
    },
    OpenInternalTab {
        url: String,
    },
    PickTorrentFile,
    SwitchTab {
        id: String,
    },
    CloseTab {
        id: String,
    },
    CloseActiveTab,
    ReopenClosedTab,
    DuplicateTab {
        id: String,
    },
    TogglePinTab {
        id: String,
    },
    CloseOtherTabs {
        id: String,
    },
    CloseTabsToRight {
        id: String,
    },
    MoveTab {
        id: String,
        to_index: usize,
    },
    ToggleTabMute {
        id: String,
    },
    SetZoom {
        #[serde(default)]
        delta: i16,
        #[serde(default)]
        reset: bool,
    },
    FindInPage {
        query: String,
        #[serde(default)]
        forward: Option<bool>,
    },
    ClearFindInPage,
    ToggleTheme,
    SetThemeMode {
        mode: String,
    },
    SetSearchEngine {
        engine: String,
    },
    ToggleAdblock,
    ToggleSiteAdblock {
        host: String,
    },
    RefreshFilters,
    RemoveSitePermission {
        host: String,
        kind: String,
    },
    ResolvePermission {
        id: u64,
        host: String,
        kind: String,
        allow: bool,
        #[serde(default)]
        remember: bool,
    },
    ToggleBookmark,
    SaveBookmark {
        title: String,
        url: String,
        #[serde(default)]
        add_to_shortcut_bar: bool,
        #[serde(default = "default_true")]
        save_to_bookmarks: bool,
        #[serde(default)]
        shortcut_title: Option<String>,
    },
    RemoveSavedPage {
        url: String,
    },
    ToggleBookmarksBar,
    RemoveBookmark {
        url: String,
    },
    RemoveHistory {
        url: String,
    },
    ClearHistory,
    AddQuickLink {
        title: String,
        url: String,
    },
    UpdateQuickLink {
        id: String,
        title: String,
        url: String,
    },
    RemoveQuickLink {
        id: String,
    },
    SetOverlay {
        open: bool,
    },
    UpdateSetting {
        key: String,
        value: serde_json::Value,
    },
    DetectBrowsers,
    ImportBrowser {
        browser_id: String,
        bookmarks: bool,
        history: bool,
    },
    StartDownload {
        url: String,
        connections: Option<u8>,
        #[serde(default)]
        file_name: Option<String>,
        #[serde(default)]
        video_id: Option<String>,
        #[serde(default)]
        force: Option<bool>,
    },
    ProbeDownload {
        url: String,
    },
    StartMuxedDownload {
        video_url: String,
        audio_url: String,
        file_name: String,
        #[serde(default)]
        video_id: Option<String>,
    },
    CancelDownload {
        id: String,
    },
    RemoveDownload {
        id: String,
    },
    ListDownloads,
    OpenDownloadsDir,
    OpenDownloadedFile {
        id: String,
    },
    AddTorrent {
        source: String,
        #[serde(default)]
        force: Option<bool>,
        #[serde(default)]
        file_indices: Option<Vec<usize>>,
    },
    InspectTorrent {
        source: String,
    },
    ToggleTorrent {
        id: String,
    },
    RemoveTorrent {
        id: String,
        #[serde(default)]
        delete_files: bool,
    },
    ListTorrentFiles {
        id: String,
        #[serde(default)]
        silent: bool,
    },
    SetTorrentFiles {
        id: String,
        file_indices: Vec<usize>,
    },
    OpenTorrentFile {
        id: String,
        file_index: usize,
    },
    ListTorrents,
    OpenTorrentsDir,
    YtFetch {
        url: String,
    },
    OpenExternalLink {
        url: String,
    },
    ExportBackup {
        sections: Vec<String>,
        #[serde(default)]
        password: Option<String>,
    },
    ImportBackup {
        #[serde(default)]
        password: Option<String>,
        #[serde(default)]
        path: Option<String>,
    },
    ClearBrowsingData {
        range: String,
        history: bool,
        cookies: bool,
        cache: bool,
    },
    PrintPage,
    SavePageAsPdf,
    WindowMinimize,
    WindowToggleMaximize,
    WindowToggleFullscreen,
    WindowClose,
    WindowDrag,
}
