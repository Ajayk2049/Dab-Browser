use crate::state::{AppEvent, AppState};
use crate::webview_ops;
use dab_core::{
    AppLinksMode, DnsProvider, DownloadSortBy, SafeSearch, SearchEngine, StartupMode, TabAutoClose,
    ThemeMode, ToolbarPosition,
};
use tao::event_loop::EventLoopProxy;
use tao::window::Window;
use wry::WebView;

use super::tab_ops::{ensure_active_webview, navigate_active};

pub(super) fn apply_startup(
    state: &mut AppState,
    window: &Window,
    chrome: &WebView,
    proxy: &EventLoopProxy<AppEvent>,
) {
    let mode = state.settings.startup_mode;
    if mode == StartupMode::ContinueLast && state.restore_session_tabs() {
        ensure_active_webview(state, window, proxy);
        state.sync_layout(window, chrome);
        state.push_state(chrome);
        return;
    }
    if let Some(url) = mode.launch_url(&state.settings.custom_homepage_url) {
        navigate_active(state, window, chrome, proxy, &url);
    }
}

pub(super) fn apply_setting(
    state: &mut AppState,
    key: &str,
    value: &serde_json::Value,
) -> Result<Option<String>, String> {
    let bool_val = || {
        value
            .as_bool()
            .ok_or_else(|| "Expected a boolean value".to_string())
    };
    let str_val = || {
        value
            .as_str()
            .map(str::to_string)
            .ok_or_else(|| "Expected a text value".to_string())
    };
    let num_val = || {
        value
            .as_u64()
            .or_else(|| value.as_f64().map(|n| n.max(0.0) as u64))
            .ok_or_else(|| "Expected a number".to_string())
    };
    match key {
        "theme_mode" => {
            state.settings.theme_mode = match str_val()?.as_str() {
                "light" => ThemeMode::Light,
                "dark" => ThemeMode::Dark,
                _ => ThemeMode::System,
            };
        }
        "startup_mode" => {
            let mode = str_val()?;
            state.settings.startup_mode =
                StartupMode::from_id(&mode).ok_or_else(|| "Unknown startup mode".to_string())?;
        }
        "custom_homepage_url" => {
            let trimmed = str_val()?.trim().to_string();
            if trimmed.is_empty() {
                return Err("Enter a website address".into());
            }
            let normalized = if trimmed.contains("://") {
                trimmed
            } else {
                format!("https://{trimmed}")
            };
            let parsed = url::Url::parse(&normalized)
                .map_err(|_| "Enter a valid web address".to_string())?;
            if parsed.host_str().is_none() || !matches!(parsed.scheme(), "http" | "https") {
                return Err("Enter a valid http(s) web address".into());
            }
            state.settings.custom_homepage_url = normalized;
            state.settings.startup_mode = StartupMode::Custom;
            return Ok(Some("Startup URL saved".into()));
        }
        "show_top_sites" => state.settings.show_top_sites = bool_val()?,
        "show_bookmarks_bar" => state.settings.show_bookmarks_bar = bool_val()?,
        "auto_close_tabs" => {
            let id = str_val()?;
            state.settings.auto_close_tabs =
                TabAutoClose::from_id(&id).ok_or_else(|| "Unknown tab policy".to_string())?;
        }
        "search_engine" => {
            let id = str_val()?;
            if id == "custom" {
                let url = state.settings.custom_search_url.trim();
                if url.is_empty() {
                    return Err("Add a custom search URL first".into());
                }
                if !url.starts_with("https://") || !url.contains("{query}") {
                    return Err("Custom search URL must be https:// and contain {query}".into());
                }
                state.settings.search_engine = SearchEngine::Custom(url.to_string());
            } else {
                state.settings.search_engine = SearchEngine::from_id(&id)
                    .ok_or_else(|| "Unknown search engine".to_string())?;
            }
        }
        "custom_search_engine" => {
            let name = value
                .get("name")
                .and_then(|v| v.as_str())
                .unwrap_or("Custom")
                .trim()
                .to_string();
            let url = value
                .get("url")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .trim()
                .to_string();
            if !url.starts_with("https://") || !url.contains("{query}") {
                return Err("Enter an https:// search URL containing {query}".into());
            }
            state.settings.custom_search_name = if name.is_empty() {
                "Custom".into()
            } else {
                name
            };
            state.settings.custom_search_url = url.clone();
            state.settings.search_engine = SearchEngine::Custom(url);
            return Ok(Some("Custom search engine saved".into()));
        }
        "search_suggestions" => {
            let enabled = bool_val()?;
            state.settings.search_suggestions = enabled;
            state.settings.suggest_enabled = enabled;
        }
        "safe_search" => {
            let id = str_val()?;
            state.settings.safe_search =
                SafeSearch::from_id(&id).ok_or_else(|| "Unknown safe search mode".to_string())?;
        }
        "download_confirm_direct" => state.settings.download_confirm_direct = bool_val()?,
        "download_confirm_torrent" => state.settings.download_confirm_torrent = bool_val()?,
        "download_parts" => {
            state.settings.download_parts = num_val()?.clamp(1, 16) as u8;
        }
        "download_max_concurrent" => {
            let limit = num_val()?.clamp(1, 999) as u16;
            state.settings.download_max_concurrent = limit;
            state.downloader.set_max_concurrent(limit as usize);
        }
        "download_sort" => {
            let id = str_val()?;
            state.settings.download_sort =
                DownloadSortBy::from_id(&id).ok_or_else(|| "Unknown sort order".to_string())?;
        }
        "app_links_mode" => {
            let id = str_val()?;
            state.settings.app_links_mode =
                AppLinksMode::from_id(&id).ok_or_else(|| "Unknown app links mode".to_string())?;
        }
        "background_play" => state.settings.background_play = bool_val()?,
        "media_controls" => state.settings.media_controls = bool_val()?,
        "secure_dns" => {
            let id = str_val()?;
            state.settings.secure_dns =
                DnsProvider::from_id(&id).ok_or_else(|| "Unknown DNS provider".to_string())?;
        }
        "custom_doh_url" => {
            let raw = str_val()?.trim().to_string();
            if !raw.is_empty() && !(raw.starts_with("https://") && raw.len() > "https://".len()) {
                return Err("Enter a valid https:// DoH endpoint".into());
            }
            state.settings.custom_doh_url = raw.clone();
            if !raw.is_empty() {
                state.settings.secure_dns = DnsProvider::Custom;
            }
            return Ok(Some("Custom DoH endpoint saved".into()));
        }
        "text_zoom_percent" => {
            let percent = num_val()?.clamp(50, 200) as u16;
            state.settings.text_zoom_percent = percent;
            state.apply_zoom();
            return Ok(Some(format!("Text size set to {percent}%")));
        }
        "toolbar_position" => {
            let id = str_val()?;
            let pos = ToolbarPosition::from_id(&id)
                .ok_or_else(|| "Unknown toolbar position".to_string())?;
            if pos == ToolbarPosition::Bottom {
                return Err("Bottom toolbar placement is an Android-only layout".into());
            }
            state.settings.toolbar_position = pos;
        }
        "autofill_enabled" => {
            state.settings.autofill_enabled = bool_val()?;
            apply_prefs_to_tabs(state);
        }
        "save_passwords" => {
            state.settings.save_passwords = bool_val()?;
            apply_prefs_to_tabs(state);
        }
        _ => return Err(format!("Unknown setting: {key}")),
    }
    Ok(None)
}

pub fn apply_prefs_to_tabs(state: &AppState) {
    let settings = state.settings.clone();
    for tab in &state.tabs {
        if let Some(wv) = &tab.webview {
            webview_ops::apply_profile_prefs(wv, &settings);
        }
    }
}

pub fn apply_color_scheme_to_tabs(state: &AppState, window: &Window, chrome: &WebView) {
    let mode = state.settings.theme_mode;
    let dark = state.effective_dark();
    webview_ops::set_window_bg_color(window, dark);
    webview_ops::apply_color_scheme(chrome, mode);
    for tab in &state.tabs {
        if let Some(wv) = &tab.webview {
            webview_ops::apply_color_scheme(wv, mode);
            webview_ops::set_webview_bg_color(wv, dark);
        }
    }
}

pub(super) fn apply_adblock_state_to_tabs(state: &AppState, enabled: bool) {
    let script =
        format!("window.__dabSetAdblockEnabled && window.__dabSetAdblockEnabled({enabled});");
    for tab in &state.tabs {
        if let Some(wv) = &tab.webview {
            let _ = wv.evaluate_script(&script);
        }
    }
}
