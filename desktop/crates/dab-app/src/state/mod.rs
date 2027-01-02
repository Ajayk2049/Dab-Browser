mod layout;
mod tabs;
mod ui_state;

pub use layout::{compact_title, is_web_url, now_unix};
pub use tabs::Tab;

use dab_adblock::AdBlockEngine;
use dab_core::{BrowserSettings, DabStore, ThemeMode};
use dab_downloader::DownloadManager;
use dab_importer::DetectedBrowser;
use dab_torrent::TorrentManager;

use crate::chrome::TOOLBAR_HEIGHT_PX;

/// Events delivered to the tao event loop from WebView callbacks and background tasks.
#[derive(Debug)]
pub enum AppEvent {
    Ipc(String),
    StateDirty,
    AdblockCountUpdated,
    AdblockDecision {
        id: u64,
        tab_id: String,
        host: String,
        blocked: bool,
    },
    TabNavigation { tab_id: String, url: String },
    TabTitle { tab_id: String, title: String },
    TabLoading { tab_id: String, loading: bool },
    TabAudio { tab_id: String, playing: bool },
    TabMuted { tab_id: String, muted: bool },
    TabHistory {
        tab_id: String,
        can_go_back: bool,
        can_go_forward: bool,
    },
    FindResult { active: usize, total: usize },
    PermissionRequested { id: u64, host: String, kind: String },
    OpenNewTab { url: String },
    OpenNewPrivateTab { url: String },
    YtFetched { payload: String },
    ExternalLink { url: String },
    PageDownload { url: String },
    DownloadProbed { payload: serde_json::Value },
    TorrentInspected { payload: serde_json::Value },
    AddTorrent { source: String },
    NJobPrepared { id: String, modules: String, call: String },
    NSolverReady,
    NSolved { id: String, raw: String },
    YtVisitorReady { url: String, visitor_data: Option<String> },
    PotCreateReady { data_json: String },
    PotIntegrityReady { token_bytes: Vec<u8>, ttl_secs: u64 },
    PotSessionReady,
    PotMinted { video_id: String, pot: Option<String> },
    PotFailed,
    CloseWindow,
}

pub struct AppState {
    pub store: DabStore,
    pub settings: BrowserSettings,
    pub downloader: DownloadManager,
    pub torrents: TorrentManager,
    pub adblock: AdBlockEngine,
    pub tabs: Vec<Tab>,
    pub active_tab_id: String,
    pub closed_tabs: Vec<(String, String)>,
    pub overlay_open: bool,
    pub detected_browsers: Vec<DetectedBrowser>,
    pub system_theme_dark: bool,
    pub window_maximized: bool,
    pub window_fullscreen: bool,
    pub initial_url: Option<String>,
    pub n_solver: crate::n_solver::NSolverHost,
    pub po_token: crate::po_token::PoTokenHost,
}

impl AppState {
    pub fn new(
        store: DabStore,
        settings: BrowserSettings,
        downloader: DownloadManager,
        torrents: TorrentManager,
        adblock: AdBlockEngine,
        system_theme_dark: bool,
    ) -> Self {
        let first = Tab::home(false);
        let active_tab_id = first.id.clone();
        downloader.set_max_concurrent(settings.download_max_concurrent as usize);
        Self {
            store,
            settings,
            downloader,
            torrents,
            adblock,
            tabs: vec![first],
            active_tab_id,
            closed_tabs: Vec::new(),
            overlay_open: false,
            detected_browsers: Vec::new(),
            system_theme_dark,
            window_maximized: false,
            window_fullscreen: false,
            initial_url: None,
            n_solver: crate::n_solver::NSolverHost::new(),
            po_token: crate::po_token::PoTokenHost::new(),
        }
    }

    pub fn toolbar_height(&self) -> f64 {
        if self.settings.bookmarks_bar_enabled {
            TOOLBAR_HEIGHT_PX + 30.0
        } else {
            TOOLBAR_HEIGHT_PX
        }
    }

    pub fn effective_dark(&self) -> bool {
        match self.settings.theme_mode {
            ThemeMode::Light => false,
            ThemeMode::Dark => true,
            ThemeMode::System => self.system_theme_dark,
        }
    }

    pub fn active_tab(&self) -> Option<&Tab> {
        self.tabs.iter().find(|t| t.id == self.active_tab_id)
    }

    pub fn active_tab_mut(&mut self) -> Option<&mut Tab> {
        self.tabs.iter_mut().find(|t| t.id == self.active_tab_id)
    }
}
