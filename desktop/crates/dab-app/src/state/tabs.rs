use dab_core::{Bookmark, HistoryEntry, SessionTab};
use uuid::Uuid;
use wry::WebView;

use super::layout::{compact_title, is_recordable, is_web_url, now_unix};
use super::AppState;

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
    pub can_go_back: bool,
    pub can_go_forward: bool,
    pub blocked_count: u64,
    pub blocked_hosts: Vec<String>,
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
            can_go_back: false,
            can_go_forward: false,
            blocked_count: 0,
            blocked_hosts: Vec::new(),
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
            can_go_back: false,
            can_go_forward: false,
            blocked_count: 0,
            blocked_hosts: Vec::new(),
            last_active_at: now_unix(),
            webview: None,
        }
    }
}

impl AppState {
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
                tab.blocked_count = 0;
                tab.blocked_hosts.clear();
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

    /// Unloads idle background tab WebViews to free memory while keeping tabs in the strip.
    /// Skips active, pinned, home, internal, and audio-playing tabs.
    pub fn sleep_idle_tabs(&mut self, idle_secs: i64) -> usize {
        let cutoff = now_unix() - idle_secs;
        let active_id = self.active_tab_id.clone();
        let mut slept = 0;
        for tab in &mut self.tabs {
            if tab.id == active_id
                || tab.is_pinned
                || tab.is_home
                || tab.is_playing_audio
                || tab.url.starts_with("dab://")
                || tab.last_active_at >= cutoff
            {
                continue;
            }
            if let Some(wv) = tab.webview.take() {
                let _ = wv.set_visible(false);
                drop(wv);
                slept += 1;
            }
        }
        slept
    }
}
