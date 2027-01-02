use dab_core::{Bookmark, BrowserSettings, HistoryEntry, QuickLink, SearchEngine, ThemeMode};
use dab_torrent::TorrentStatus;
use serde::Serialize;
use wry::WebView;

use super::layout::is_web_url;
use super::AppState;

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
struct UiClosedTab {
    url: String,
    title: String,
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
    active_can_go_back: bool,
    active_can_go_forward: bool,
    active_bookmarked: bool,
    active_in_shortcut_bar: bool,
    tabs: Vec<UiTab>,
    closed_tabs: Vec<UiClosedTab>,
    bookmark_count: usize,
    history_count: usize,
    active_downloads: usize,
    active_torrents: usize,
    adblock_enabled: bool,
    active_site_adblock_allowed: bool,
    blocked_count: u64,
    active_tab_blocked_count: u64,
    active_tab_blocked_hosts: Vec<String>,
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

impl AppState {
    pub fn push_state(&self, chrome: &WebView) {
        let active = self.active_tab();
        let (bookmark_count, history_count) = self.store.counts().unwrap_or((0, 0));
        let bookmarks = self.store.list_bookmarks(200).unwrap_or_default();
        let history = self.store.list_history(80).unwrap_or_default();
        let active_bookmarked = active
            .filter(|t| !t.is_home && is_web_url(&t.url))
            .and_then(|t| self.store.is_bookmarked(&t.url).ok())
            .unwrap_or(false);
        let active_in_shortcut_bar = active
            .filter(|t| !t.is_home && is_web_url(&t.url))
            .is_some_and(|t| {
                self.settings
                    .quick_links
                    .iter()
                    .any(|l| crate::ipc::same_page_url(&l.url, &t.url))
            });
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
            active_can_go_back: active.map(|t| t.can_go_back).unwrap_or(false),
            active_can_go_forward: active.map(|t| t.can_go_forward).unwrap_or(false),
            active_bookmarked,
            active_in_shortcut_bar,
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
            closed_tabs: self
                .closed_tabs
                .iter()
                .rev()
                .take(8)
                .map(|(url, title)| UiClosedTab {
                    url: url.clone(),
                    title: title.clone(),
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
            active_tab_blocked_count: active.map(|t| t.blocked_count).unwrap_or(0),
            active_tab_blocked_hosts: active
                .map(|t| t.blocked_hosts.clone())
                .unwrap_or_default(),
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
}
