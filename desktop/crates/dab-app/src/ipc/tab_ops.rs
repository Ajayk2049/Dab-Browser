use crate::state::{compact_title, now_unix, AppEvent, AppState, Tab};
use crate::webview_ops;
use dab_core::{resolve_omnibox_input_with_safe, HistoryEntry};
use tao::dpi::{LogicalPosition, LogicalSize};
use tao::event_loop::EventLoopProxy;
use tao::window::Window;
use wry::{Rect, WebView, WebViewBuilder};

use super::download_ops::{push_downloads, push_torrents};

pub(super) fn open_new_tab(
    state: &mut AppState,
    window: &Window,
    chrome: &WebView,
    is_private: bool,
) {
    state.pause_active_media();
    state.overlay_open = false;
    let tab = Tab::home(is_private);
    state.active_tab_id = tab.id.clone();
    state.tabs.push(tab);
    state.sync_layout(window, chrome);
    state.push_state(chrome);
    state.save_session();
}

pub(super) fn go_home(state: &mut AppState, window: &Window, chrome: &WebView) {
    state.pause_active_media();
    state.overlay_open = false;
    if let Some(tab) = state.active_tab_mut() {
        if let Some(wv) = tab.webview.take() {
            let _ = wv.set_visible(false);
            drop(wv);
        }
        tab.is_home = true;
        tab.url = "dab://home".to_string();
        tab.title = if tab.is_private {
            "Private Tab"
        } else {
            "New Tab"
        }
        .to_string();
        tab.last_active_at = now_unix();
    }
    state.sync_layout(window, chrome);
    state.push_state(chrome);
    state.save_session();
}

pub(super) fn open_internal_tab(
    state: &mut AppState,
    window: &Window,
    chrome: &WebView,
    raw_url: &str,
) {
    let url = match raw_url.trim().to_ascii_lowercase().as_str() {
        "dab://downloads" => "dab://downloads",
        "dab://settings" => "dab://settings",
        "dab://bookmarks" => "dab://bookmarks",
        "dab://history" => "dab://history",
        _ => {
            go_home(state, window, chrome);
            return;
        }
    };
    let title = match url {
        "dab://downloads" => "Downloads",
        "dab://settings" => "Settings",
        "dab://bookmarks" => "Bookmarks",
        "dab://history" => "History",
        _ => "New Tab",
    };
    state.pause_active_media();
    state.overlay_open = false;
    if let Some(existing_id) = state
        .tabs
        .iter()
        .find(|t| t.url == url)
        .map(|t| t.id.clone())
    {
        state.active_tab_id = existing_id;
        if let Some(t) = state.active_tab_mut() {
            t.last_active_at = now_unix();
        }
    } else {
        let mut tab = Tab::loading(url.to_string(), title.to_string(), false);
        tab.is_home = false;
        tab.webview = None;
        state.active_tab_id = tab.id.clone();
        state.tabs.push(tab);
    }
    state.sync_layout(window, chrome);
    state.push_state(chrome);
    push_downloads(state, chrome);
    push_torrents(state, chrome);
    state.save_session();
}

pub(super) fn navigate_active(
    state: &mut AppState,
    window: &Window,
    chrome: &WebView,
    proxy: &EventLoopProxy<AppEvent>,
    raw_url: &str,
) {
    state.overlay_open = false;
    let resolved = resolve_omnibox_input_with_safe(
        raw_url,
        &state.settings.search_engine,
        state.settings.safe_search,
    );
    let resolved = if state.adblock.is_enabled() && !state.adblock.is_allowlisted(&resolved) {
        dab_adblock::query_filter::strip_tracking_params(&resolved)
    } else {
        resolved
    };
    if resolved == "dab://home" {
        go_home(state, window, chrome);
        return;
    }
    if resolved.starts_with("dab://") {
        open_internal_tab(state, window, chrome, &resolved);
        return;
    }
    let Some(tab_idx) = state.tabs.iter().position(|t| t.id == state.active_tab_id) else {
        return;
    };
    let title = compact_title(&resolved);
    let is_private = state.tabs[tab_idx].is_private;
    let had_webview = state.tabs[tab_idx].webview.is_some();
    {
        let tab = &mut state.tabs[tab_idx];
        tab.is_home = false;
        tab.url = resolved.clone();
        tab.title = title.clone();
        tab.last_active_at = now_unix();
    }
    if !is_private {
        let _ = state.store.upsert_history(&HistoryEntry::new(
            title,
            resolved.clone(),
            1,
            now_unix(),
            None,
        ));
    }
    if had_webview {
        if let Some(wv) = &state.tabs[tab_idx].webview {
            let _ = wv.load_url(&resolved);
        }
    } else {
        ensure_tab_webview(state, window, tab_idx, proxy);
    }
    state.sync_layout(window, chrome);
    state.push_state(chrome);
    state.save_session();
}

pub(super) fn ensure_active_webview(
    state: &mut AppState,
    window: &Window,
    proxy: &EventLoopProxy<AppEvent>,
) {
    if let Some(idx) = state.tabs.iter().position(|t| t.id == state.active_tab_id) {
        ensure_tab_webview(state, window, idx, proxy);
    }
}

pub(super) fn ensure_tab_webview(
    state: &mut AppState,
    window: &Window,
    tab_idx: usize,
    proxy: &EventLoopProxy<AppEvent>,
) {
    if state
        .tabs
        .get(tab_idx)
        .is_none_or(|t| t.is_home || t.url.starts_with("dab://") || t.webview.is_some())
    {
        return;
    }
    let tab_id = state.tabs[tab_idx].id.clone();
    let url = state.tabs[tab_idx].url.clone();
    let is_private = state.tabs[tab_idx].is_private;
    let settings = state.settings.clone();
    let size = window.inner_size().to_logical::<f64>(window.scale_factor());

    let adblock = state.adblock.clone();
    let nav_proxy = proxy.clone();
    let nav_tab_id = tab_id.clone();
    let nav_ab = adblock.clone();
    let ext_proxy = proxy.clone();
    let title_proxy = proxy.clone();
    let title_tab_id = tab_id.clone();
    let popup_proxy = proxy.clone();
    let popup_ab = adblock.clone();
    let download_proxy = proxy.clone();
    let adblock_for_hook = adblock.clone();

    let toolbar_h = state.toolbar_height();
    let bounds = Rect {
        position: LogicalPosition::new(0.0, toolbar_h).into(),
        size: LogicalSize::new(size.width, (size.height - toolbar_h).max(0.0)).into(),
    };

    let dark = state.effective_dark();
    let bg_rgba = if dark {
        (12, 14, 20, 255)
    } else {
        (248, 250, 252, 255)
    };
    let builder = WebViewBuilder::new()
        .with_url(&url)
        .with_incognito(is_private)
        .with_background_color(bg_rgba)
        .with_bounds(bounds)
        .with_visible(false)
        .with_initialization_script(&crate::adblock_cosmetic::init_script(
            adblock.is_enabled(),
        ))
        .with_navigation_handler(move |target| {
            let lower = target.to_ascii_lowercase();
            let external = lower.contains(':')
                && !(lower.starts_with("http://")
                    || lower.starts_with("https://")
                    || lower.starts_with("file://")
                    || lower.starts_with("about:")
                    || lower.starts_with("data:")
                    || lower.starts_with("blob:")
                    || lower.starts_with("javascript:"));
            if lower.starts_with("magnet:") {
                let _ = ext_proxy.send_event(AppEvent::AddTorrent { source: target });
                return false;
            }
            if external {
                let _ = ext_proxy.send_event(AppEvent::ExternalLink { url: target });
                return false;
            }
            if nav_ab.should_block_navigation(&target) {
                let _ = nav_proxy.send_event(AppEvent::StateDirty);
                return false;
            }
            let _ = nav_proxy.send_event(AppEvent::TabNavigation {
                tab_id: nav_tab_id.clone(),
                url: target,
            });
            true
        })
        .with_document_title_changed_handler(move |title| {
            let _ = title_proxy.send_event(AppEvent::TabTitle {
                tab_id: title_tab_id.clone(),
                title,
            });
        })
        .with_new_window_req_handler(move |target| {
            if popup_ab.should_block_navigation(&target) {
                let _ = popup_proxy.send_event(AppEvent::AdblockCountUpdated);
                return false;
            }
            let _ = popup_proxy.send_event(AppEvent::OpenNewTab { url: target });
            false
        })
        .with_download_started_handler(move |url, _path| {
            if !(url.starts_with("http://") || url.starts_with("https://")) {
                return true;
            }
            let path_part = url.split(['?', '#']).next().unwrap_or(&url);
            if path_part.to_ascii_lowercase().ends_with(".torrent") {
                let _ = download_proxy.send_event(AppEvent::AddTorrent { source: url });
                return false;
            }
            let _ = download_proxy.send_event(AppEvent::PageDownload { url });
            false
        });

    if let Ok(wv) = builder.build_as_child(window) {
        crate::adblock_hook::install(&wv, tab_id.clone(), adblock_for_hook, proxy.clone());
        webview_ops::install_source_changed_hook(&wv, tab_id.clone(), proxy.clone());
        crate::webview_tab_events::install_tab_event_hooks(&wv, tab_id.clone(), proxy.clone());
        crate::site_controls::install_permission_hook(&wv, proxy.clone());
        crate::page_context_menu::install_page_context_menu(&wv, proxy.clone());
        webview_ops::set_zoom(&wv, settings.text_zoom_percent);
        webview_ops::apply_color_scheme(&wv, settings.theme_mode);
        webview_ops::set_webview_bg_color(&wv, dark);
        webview_ops::apply_profile_prefs(&wv, &settings);
        if let Some(tab) = state.tabs.get_mut(tab_idx) {
            tab.webview = Some(wv);
        }
    }
}

pub(super) fn active_webview(state: &AppState) -> Option<&WebView> {
    state
        .active_tab()
        .filter(|t| !t.is_home)
        .and_then(|t| t.webview.as_ref())
}

pub(super) fn inject_cosmetic_for_tab(state: &AppState, tab_id: &str, url: &str) {
    let css = state.adblock.cosmetic_css(url);
    if css.is_empty() {
        return;
    }
    let Some(wv) = state
        .tabs
        .iter()
        .find(|t| t.id == tab_id && !t.is_home)
        .and_then(|t| t.webview.as_ref())
    else {
        return;
    };
    let Ok(css_json) = serde_json::to_string(&css) else {
        return;
    };
    let js = format!(
        "(function(){{try{{var s=document.getElementById('__dab-cosmetic-css');if(!s){{s=document.createElement('style');s.id='__dab-cosmetic-css';(document.head||document.documentElement).appendChild(s);}}s.textContent={css_json};}}catch(_){{}}}})();"
    );
    let _ = wv.evaluate_script(&js);
}

pub(super) fn eval_active(state: &AppState, script: &str) {
    let is_live_web = state
        .active_tab()
        .is_some_and(|t| !t.is_home && !t.url.starts_with("dab://"));
    if !is_live_web {
        return;
    }
    if let Some(wv) = active_webview(state) {
        let _ = wv.evaluate_script(script);
    }
}
