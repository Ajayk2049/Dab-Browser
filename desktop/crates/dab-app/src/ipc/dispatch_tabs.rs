use crate::state::{now_unix, AppEvent, AppState, Tab};
use tao::event_loop::EventLoopProxy;
use tao::window::Window;
use wry::WebView;

use super::helpers::toast;
use super::tab_ops::{ensure_active_webview, ensure_tab_webview};

pub(super) fn switch_tab(
    state: &mut AppState,
    window: &Window,
    chrome: &WebView,
    proxy: &EventLoopProxy<AppEvent>,
    id: String,
) {
    if state.tabs.iter().any(|t| t.id == id) {
        if state.active_tab_id != id {
            state.pause_active_media();
        }
        state.overlay_open = false;
        state.active_tab_id = id;
        if let Some(tab) = state.active_tab_mut() {
            tab.last_active_at = now_unix();
        }
        if let Some(idx) = state.tabs.iter().position(|t| t.id == state.active_tab_id) {
            ensure_tab_webview(state, window, idx, proxy);
        }
        state.sync_layout(window, chrome);
        state.push_state(chrome);
        state.save_session();
    }
}

pub(super) fn close_tab_and_sync(
    state: &mut AppState,
    window: &Window,
    chrome: &WebView,
    proxy: &EventLoopProxy<AppEvent>,
    id: &str,
) {
    state.close_tab(id);
    ensure_active_webview(state, window, proxy);
    state.sync_layout(window, chrome);
    state.push_state(chrome);
    state.save_session();
}

pub(super) fn reopen_closed_tab(
    state: &mut AppState,
    window: &Window,
    chrome: &WebView,
    proxy: &EventLoopProxy<AppEvent>,
) {
    if let Some((url, title)) = state.closed_tabs.pop() {
        state.overlay_open = false;
        let tab = Tab::loading(url, title, false);
        let new_id = tab.id.clone();
        state.tabs.push(tab);
        state.active_tab_id = new_id;
        ensure_active_webview(state, window, proxy);
        state.sync_layout(window, chrome);
        state.push_state(chrome);
        state.save_session();
    } else {
        toast(chrome, "No recently closed tabs");
    }
}

pub(super) fn duplicate_tab(
    state: &mut AppState,
    window: &Window,
    chrome: &WebView,
    proxy: &EventLoopProxy<AppEvent>,
    id: &str,
) {
    if let Some(pos) = state.tabs.iter().position(|t| t.id == id) {
        let src = &state.tabs[pos];
        let mut dup = if src.is_home {
            Tab::home(src.is_private)
        } else {
            Tab::loading(src.url.clone(), src.title.clone(), src.is_private)
        };
        dup.is_pinned = false;
        let new_id = dup.id.clone();
        state.tabs.insert(pos + 1, dup);
        state.active_tab_id = new_id;
        ensure_active_webview(state, window, proxy);
        state.sync_layout(window, chrome);
        state.push_state(chrome);
        state.save_session();
    }
}

pub(super) fn toggle_pin_tab(state: &mut AppState, chrome: &WebView, id: &str) {
    if let Some(pos) = state.tabs.iter().position(|t| t.id == id) {
        let mut tab = state.tabs.remove(pos);
        tab.is_pinned = !tab.is_pinned;
        let pin_count = state.tabs.iter().filter(|t| t.is_pinned).count();
        state.tabs.insert(pin_count, tab);
        state.push_state(chrome);
        state.save_session();
    }
}

pub(super) fn close_other_tabs(
    state: &mut AppState,
    window: &Window,
    chrome: &WebView,
    proxy: &EventLoopProxy<AppEvent>,
    id: String,
) {
    let to_close: Vec<String> = state
        .tabs
        .iter()
        .filter(|t| t.id != id && !t.is_pinned)
        .map(|t| t.id.clone())
        .collect();
    for cid in to_close {
        state.close_tab(&cid);
    }
    if state.tabs.iter().any(|t| t.id == id) {
        state.active_tab_id = id;
    }
    ensure_active_webview(state, window, proxy);
    state.sync_layout(window, chrome);
    state.push_state(chrome);
    state.save_session();
}

pub(super) fn close_tabs_to_right(
    state: &mut AppState,
    window: &Window,
    chrome: &WebView,
    proxy: &EventLoopProxy<AppEvent>,
    id: &str,
) {
    if let Some(pos) = state.tabs.iter().position(|t| t.id == id) {
        let to_close: Vec<String> = state.tabs[pos + 1..]
            .iter()
            .filter(|t| !t.is_pinned)
            .map(|t| t.id.clone())
            .collect();
        for cid in to_close {
            state.close_tab(&cid);
        }
        ensure_active_webview(state, window, proxy);
        state.sync_layout(window, chrome);
        state.push_state(chrome);
        state.save_session();
    }
}

pub(super) fn move_tab(state: &mut AppState, chrome: &WebView, id: &str, to_index: usize) {
    if let Some(from) = state.tabs.iter().position(|t| t.id == id) {
        let tab = state.tabs.remove(from);
        let pin_count = state.tabs.iter().filter(|t| t.is_pinned).count();
        let clamped = if tab.is_pinned {
            to_index.min(pin_count)
        } else {
            to_index.max(pin_count).min(state.tabs.len())
        };
        state.tabs.insert(clamped, tab);
        state.push_state(chrome);
        state.save_session();
    }
}
