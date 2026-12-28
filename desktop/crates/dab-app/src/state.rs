use crate::chrome::TOOLBAR_HEIGHT_PX;
use dab_adblock::AdBlockEngine;
use dab_core::{
    Bookmark, BrowserSettings, DabStore, HistoryEntry, QuickLink, SearchEngine, SessionTab,
    ThemeMode,
};
use dab_downloader::DownloadManager;
use dab_importer::DetectedBrowser;
use dab_torrent::{TorrentManager, TorrentStatus};
use serde::Serialize;
use tao::dpi::{LogicalPosition, LogicalSize};
use tao::window::Window;
use uuid::Uuid;
use wry::{Rect, WebView};

/// Events delivered to the tao event loop from WebView callbacks and background tasks.
#[derive(Debug)]
pub enum AppEvent {
    Ipc(String),
    StateDirty,
    AdblockCountUpdated,
    AdblockDecision { id: u64, blocked: bool },
    TabNavigation { tab_id: String, url: String },
    TabTitle { tab_id: String, title: String },
    TabLoading { tab_id: String, loading: bool },
    TabAudio { tab_id: String, playing: bool },
    TabMuted { tab_id: String, muted: bool },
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

pub struct Tab {
    pub id: String,
    pub title: String,
    pub url: String,
    pub is_private: bool,
    pub is_home: bool,
    pub is_loading: bool,
    pub is_playing_audio: bool,
    pub is_muted: bool,
    pub is_pinned: bool,
    pub last_active_at: i64,
    pub webview: Option<WebView>,
}

impl Tab {
    pub fn home(is_private: bool) -> Self {
        Self {
            id: Uuid::new_v4().to_string(),
            title: if is_private { "Private Tab" } else { "New Tab" }.to_string(),
            url: "dab://home".to_string(),
            is_private,
            is_home: true,
            is_loading: false,
            is_playing_audio: false,
            is_muted: false,
            is_pinned: false,
            last_active_at: now_unix(),
            webview: None,
        }
    }

    pub fn loading(url: String, title: String, is_private: bool) -> Self {
        Self {
            id: Uuid::new_v4().to_string(),
            title: if title.is_empty() {
                compact_title(&url)
            } else {
                title
            },
            url,
            is_private,
            is_home: false,
            is_loading: true,
            is_playing_audio: false,
            is_muted: false,
            is_pinned: false,
            last_active_at: now_unix(),
            webview: None,
        }
    }
}

#[derive(Debug, Serialize)]
struct UiTab {
    id: String,
    title: String,
    url: String,
    is_private: bool,
    is_home: bool,
    is_loading: bool,
    is_playing_audio: bool,
    is_muted: bool,
    is_pinned: bool,
}

#[derive(Debug, Serialize)]
struct UiState {
    theme: &'static str,
    theme_mode: &'static str,
    search_engine: &'static str,
    search_engine_label: String,
    active_tab_id: String,
    active_url: String,
    active_title: String,
    active_is_private: bool,
    active_is_home: bool,
    active_bookmarked: bool,
    tabs: Vec<UiTab>,
    bookmark_count: usize,
    history_count: usize,
    active_downloads: usize,
    active_torrents: usize,
    adblock_enabled: bool,
    active_site_adblock_allowed: bool,
    blocked_count: u64,
    adblock_rules: u64,
    quick_links: Vec<QuickLink>,
    bookmarks: Vec<Bookmark>,
    history: Vec<HistoryEntry>,
    download_dir: String,
    torrent_dir: String,
    maximized: bool,
    fullscreen: bool,
    zoom_percent: u16,
    bookmarks_bar_enabled: bool,
    toolbar_height: f64,
    app_version: &'static str,
    settings: BrowserSettings,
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

    pub fn push_state(&self, chrome: &WebView) {
        let active = self.active_tab();
        let (bookmark_count, history_count) = self.store.counts().unwrap_or((0, 0));
        let bookmarks = self.store.list_bookmarks(200).unwrap_or_default();
        let history = self.store.list_history(80).unwrap_or_default();
        let active_bookmarked = active
            .filter(|t| !t.is_home && is_web_url(&t.url))
            .and_then(|t| self.store.is_bookmarked(&t.url).ok())
            .unwrap_or(false);
        let torrents = self.torrents.list();
        let active_torrents = torrents
            .iter()
            .filter(|t| {
                matches!(
                    t.status,
                    TorrentStatus::Initializing | TorrentStatus::Downloading
                )
            })
            .count();

        let state = UiState {
            theme: if self.effective_dark() {
                "dark"
            } else {
                "light"
            },
            theme_mode: match self.settings.theme_mode {
                ThemeMode::System => "system",
                ThemeMode::Light => "light",
                ThemeMode::Dark => "dark",
            },
            search_engine: self.settings.search_engine.id(),
            search_engine_label: match &self.settings.search_engine {
                SearchEngine::Custom(_) => {
                    let name = self.settings.custom_search_name.trim();
                    if name.is_empty() {
                        "Custom".to_string()
                    } else {
                        name.to_string()
                    }
                }
                other => other.label().to_string(),
            },
            active_tab_id: self.active_tab_id.clone(),
            active_url: active.map(|t| t.url.clone()).unwrap_or_default(),
            active_title: active.map(|t| t.title.clone()).unwrap_or_default(),
            active_is_private: active.map(|t| t.is_private).unwrap_or(false),
            active_is_home: active.map(|t| t.is_home).unwrap_or(true),
            active_bookmarked,
            tabs: self
                .tabs
                .iter()
                .map(|t| UiTab {
                    id: t.id.clone(),
                    title: t.title.clone(),
                    url: t.url.clone(),
                    is_private: t.is_private,
                    is_home: t.is_home,
                    is_loading: t.is_loading,
                    is_playing_audio: t.is_playing_audio,
                    is_muted: t.is_muted,
                    is_pinned: t.is_pinned,
                })
                .collect(),
            bookmark_count,
            history_count,
            active_downloads: self.downloader.active_count(),
            active_torrents,
            adblock_enabled: self.adblock.is_enabled(),
            active_site_adblock_allowed: active
                .filter(|t| !t.is_home && is_web_url(&t.url))
                .is_some_and(|t| self.adblock.is_allowlisted(&t.url)),
            blocked_count: self.adblock.blocked_count(),
            adblock_rules: self.adblock.rule_count(),
            quick_links: self.settings.quick_links.clone(),
            bookmarks,
            history,
            download_dir: self.downloader.default_dir().to_string_lossy().to_string(),
            torrent_dir: self.torrents.output_dir().to_string_lossy().to_string(),
            maximized: self.window_maximized,
            fullscreen: self.window_fullscreen,
            zoom_percent: self.settings.text_zoom_percent,
            bookmarks_bar_enabled: self.settings.bookmarks_bar_enabled,
            toolbar_height: self.toolbar_height(),
            app_version: env!("CARGO_PKG_VERSION"),
            settings: self.settings.clone(),
        };
        if let Ok(json) = serde_json::to_string(&state) {
            let _ = chrome.evaluate_script(&format!("window.__dabUpdateState({json});"));
        }
    }

    pub fn sync_layout(&self, window: &Window, chrome: &WebView) {
        let size = window.inner_size().to_logical::<f64>(window.scale_factor());
        let active = self.active_tab();
        let has_content = active.is_some_and(|t| {
            !t.is_home && !t.url.starts_with("dab://") && t.webview.is_some()
        });

        let toolbar_h = self.toolbar_height();
        let chrome_height = if has_content && !self.overlay_open {
            toolbar_h
        } else {
            size.height
        };
        // Expand/position chrome BEFORE hiding the previous tab WebView so
        // Windows never exposes an unpainted white background frame in between.
        let _ = chrome.set_bounds(Rect {
            position: LogicalPosition::new(0.0, 0.0).into(),
            size: LogicalSize::new(size.width, chrome_height).into(),
        });

        let content_rect = Rect {
            position: LogicalPosition::new(0.0, toolbar_h).into(),
            size: LogicalSize::new(size.width, (size.height - toolbar_h).max(0.0)).into(),
        };
        if !has_content {
            crate::webview_ops::raise_chrome_above_tabs(window);
        }
        for tab in &self.tabs {
            if let Some(wv) = &tab.webview {
                let visible = has_content && tab.id == self.active_tab_id;
                let _ = wv.set_bounds(content_rect);
                let _ = wv.set_visible(visible);
            }
        }
        if self.overlay_open && has_content {
            crate::webview_ops::raise_chrome_above_tabs(window);
        }
    }

    pub fn close_tab(&mut self, id: &str) {
        if let Some(idx) = self.tabs.iter().position(|t| t.id == id) {
            let tab_ref = &self.tabs[idx];
            if !tab_ref.is_private && !tab_ref.is_home && is_web_url(&tab_ref.url) {
                self.closed_tabs
                    .push((tab_ref.url.clone(), tab_ref.title.clone()));
                if self.closed_tabs.len() > 25 {
                    self.closed_tabs.remove(0);
                }
            }
            if let Some(wv) = self.tabs[idx].webview.take() {
                let _ = wv.set_visible(false);
                drop(wv);
            }
            self.tabs.remove(idx);
            if self.tabs.is_empty() {
                let fresh = Tab::home(false);
                self.active_tab_id = fresh.id.clone();
                self.tabs.push(fresh);
            } else if self.active_tab_id == id {
                self.active_tab_id = self.tabs[idx.min(self.tabs.len() - 1)].id.clone();
                if let Some(tab) = self.active_tab_mut() {
                    tab.last_active_at = now_unix();
                }
            }
        }
    }

    pub fn toggle_bookmark_active(&mut self) -> bool {
        let Some(tab) = self.active_tab_mut() else {
            return false;
        };
        if tab.is_home || !is_web_url(&tab.url) {
            return false;
        }
        let url = tab.url.clone();
        let title = if tab.title.trim().is_empty() || tab.title == compact_title(&url) {
            compact_title(&url)
        } else {
            tab.title.clone()
        };
        let bookmarked = self.store.is_bookmarked(&url).unwrap_or(false);
        if bookmarked {
            let _ = self.store.remove_bookmark_by_url(&url);
            false
        } else {
            let _ = self
                .store
                .add_bookmark(&Bookmark::new(title, url, "Bookmarks", None));
            true
        }
    }

    /// Mirrors in-page navigations reported by WebView2 back into tab state + history.
    pub fn update_tab_navigation(&mut self, tab_id: &str, url: &str) -> bool {
        let trimmed = url.trim();
        if trimmed.is_empty() || trimmed == "about:blank" {
            return false;
        }
        let mut changed = false;
        let mut record = None;
        if let Some(tab) = self.tabs.iter_mut().find(|t| t.id == tab_id) {
            if tab.url != trimmed || tab.is_home {
                tab.url = trimmed.to_string();
                tab.is_home = false;
                tab.title = compact_title(trimmed);
                changed = true;
                if !tab.is_private && is_recordable(trimmed) {
                    record = Some((tab.title.clone(), trimmed.to_string()));
                }
            }
        }
        if let Some((title, url)) = record {
            let _ = self
                .store
                .upsert_history(&HistoryEntry::new(title, url, 1, now_unix(), None));
        }
        changed
    }

    pub fn update_tab_title(&mut self, tab_id: &str, title: &str) -> bool {
        let clean = title.trim();
        if clean.is_empty() {
            return false;
        }
        let mut changed = false;
        let mut update = None;
        if let Some(tab) = self.tabs.iter_mut().find(|t| t.id == tab_id) {
            if !tab.is_home && tab.title != clean {
                tab.title = clean.to_string();
                changed = true;
                if !tab.is_private && is_recordable(&tab.url) {
                    update = Some(tab.url.clone());
                }
            }
        }
        if let Some(url) = update {
            let _ = self.store.update_history_title(&url, clean);
        }
        changed
    }

    /// Pauses media playback in the active tab when background play is disabled.
    pub fn pause_active_media(&self) {
        if self.settings.background_play {
            return;
        }
        if let Some(wv) = self.active_tab().and_then(|t| t.webview.as_ref()) {
            let _ = wv.evaluate_script(
                "document.querySelectorAll('video,audio').forEach(m=>{try{m.pause()}catch(e){}});",
            );
        }
    }

    pub fn apply_zoom(&self) {
        let scale = self.settings.text_zoom_percent.clamp(50, 200) as f64 / 100.0;
        for tab in &self.tabs {
            if let Some(wv) = &tab.webview {
                let _ = wv.zoom(scale);
            }
        }
    }

    /// Mirrors current non-private tabs into `settings.session_tabs` and persists them.
    pub fn save_session(&mut self) {
        let tabs: Vec<SessionTab> = self
            .tabs
            .iter()
            .filter(|t| !t.is_private && !t.is_home && is_recordable(&t.url))
            .map(|t| SessionTab {
                url: t.url.clone(),
                title: t.title.clone(),
                last_active_at: t.last_active_at,
                is_pinned: t.is_pinned,
            })
            .collect();
        self.settings.session_tabs = tabs;
        let _ = self.store.save_settings(&self.settings);
    }

    /// Restores saved session tabs, respecting the auto-close inactivity window.
    /// Returns true when at least one tab was restored.
    pub fn restore_session_tabs(&mut self) -> bool {
        let now = now_unix();
        let cutoff = self
            .settings
            .auto_close_tabs
            .days()
            .map(|days| now - (days as i64) * 86_400);
        let saved: Vec<SessionTab> = self
            .settings
            .session_tabs
            .iter()
            .filter(|tab| !tab.url.trim().is_empty())
            .filter(|tab| cutoff.is_none_or(|c| tab.last_active_at >= c || tab.last_active_at == 0))
            .take(24)
            .cloned()
            .collect();
        if saved.is_empty() {
            return false;
        }
        self.tabs.clear();
        for s in &saved {
            let mut tab = Tab::loading(s.url.clone(), s.title.clone(), false);
            tab.is_pinned = s.is_pinned;
            tab.last_active_at = if s.last_active_at == 0 {
                now
            } else {
                s.last_active_at
            };
            self.tabs.push(tab);
        }
        self.active_tab_id = self.tabs.last().map(|t| t.id.clone()).unwrap_or_default();
        if let Some(tab) = self.active_tab_mut() {
            tab.last_active_at = now;
        }
        true
    }

    /// Closes inactive tabs older than the configured auto-close period.
    /// Returns the number of tabs closed.
    pub fn auto_close_inactive_tabs(&mut self) -> usize {
        let Some(days) = self.settings.auto_close_tabs.days() else {
            return 0;
        };
        let cutoff = now_unix() - (days as i64) * 86_400;
        let active_id = self.active_tab_id.clone();
        let before = self.tabs.len();
        self.tabs
            .retain(|tab| tab.id == active_id || tab.last_active_at >= cutoff);
        if self.tabs.is_empty() {
            let fresh = Tab::home(false);
            self.active_tab_id = fresh.id.clone();
            self.tabs.push(fresh);
        }
        before.saturating_sub(self.tabs.len())
    }
}

pub fn compact_title(url: &str) -> String {
    let after_scheme = url
        .trim_start_matches("https://")
        .trim_start_matches("http://")
        .trim_start_matches("file://");
    let no_www = after_scheme.trim_start_matches("www.");
    let host = no_www
        .split(['/', '?', '#'])
        .next()
        .unwrap_or(no_www)
        .trim();
    if host.is_empty() {
        url.to_string()
    } else {
        host.to_string()
    }
}

pub fn now_unix() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

pub fn is_web_url(url: &str) -> bool {
    url.starts_with("https://") || url.starts_with("http://") || url.starts_with("file://")
}

fn is_recordable(url: &str) -> bool {
    is_web_url(url)
}
