use crate::backup;
use crate::state::{now_unix, AppEvent, AppState};
use crate::webview_ops;
use dab_core::{SearchEngine, ThemeMode};
use dab_importer::{detect_installed_browsers, import_from_browser};
use tao::event_loop::EventLoopProxy;
use tao::window::{Fullscreen, Window};
use wry::WebView;

use super::dispatch_downloads::handle_download_command;
use super::dispatch_tabs;
use super::helpers::{is_external_scheme, normalize_quick_link, same_page_url, toast};
use super::settings_ops::{apply_adblock_state_to_tabs, apply_color_scheme_to_tabs, apply_setting, apply_startup};
use super::tab_ops::{
    active_webview, eval_active, go_home, navigate_active, open_internal_tab, open_new_tab,
};
use super::IpcCommand;

pub fn handle_command(
    state: &mut AppState,
    window: &Window,
    chrome: &WebView,
    raw: &str,
    proxy: &EventLoopProxy<AppEvent>,
) {
    let Ok(cmd) = serde_json::from_str::<IpcCommand>(raw) else {
        return;
    };
    match cmd {
        IpcCommand::Ready => {
            state.push_state(chrome);
            state.sync_layout(window, chrome);
            if let Some(url) = state.initial_url.take() {
                navigate_active(state, window, chrome, proxy, &url);
            } else {
                apply_startup(state, window, chrome, proxy);
            }
            webview_ops::apply_color_scheme(chrome, state.settings.theme_mode);
            webview_ops::apply_profile_prefs(chrome, &state.settings);
        }
        IpcCommand::SetOverlay { open } => {
            state.overlay_open = open;
            state.sync_layout(window, chrome);
        }
        IpcCommand::Navigate { url } => navigate_active(state, window, chrome, proxy, &url),
        IpcCommand::Back => eval_active(state, "history.back();"),
        IpcCommand::Forward => eval_active(state, "history.forward();"),
        IpcCommand::Reload => eval_active(state, "location.reload();"),
        IpcCommand::Home => go_home(state, window, chrome),
        IpcCommand::NewTab { is_private } => {
            open_new_tab(state, window, chrome, is_private);
        }
        IpcCommand::OpenInternalTab { url } => {
            open_internal_tab(state, window, chrome, &url);
        }
        IpcCommand::PickTorrentFile => {
            let proxy_bg = proxy.clone();
            std::thread::spawn(move || {
                if let Some(path) = rfd::FileDialog::new()
                    .set_title("Open .torrent file")
                    .add_filter("BitTorrent files", &["torrent"])
                    .pick_file()
                {
                    let source = path.to_string_lossy().to_string();
                    let _ = proxy_bg.send_event(AppEvent::AddTorrent { source });
                }
            });
        }
        IpcCommand::SwitchTab { id } => dispatch_tabs::switch_tab(state, window, chrome, proxy, id),
        IpcCommand::CloseTab { id } => dispatch_tabs::close_tab_and_sync(state, window, chrome, proxy, &id),
        IpcCommand::CloseActiveTab => {
            let id = state.active_tab_id.clone();
            dispatch_tabs::close_tab_and_sync(state, window, chrome, proxy, &id);
        }
        IpcCommand::ReopenClosedTab => dispatch_tabs::reopen_closed_tab(state, window, chrome, proxy),
        IpcCommand::DuplicateTab { id } => dispatch_tabs::duplicate_tab(state, window, chrome, proxy, &id),
        IpcCommand::TogglePinTab { id } => dispatch_tabs::toggle_pin_tab(state, chrome, &id),
        IpcCommand::CloseOtherTabs { id } => dispatch_tabs::close_other_tabs(state, window, chrome, proxy, id),
        IpcCommand::CloseTabsToRight { id } => dispatch_tabs::close_tabs_to_right(state, window, chrome, proxy, &id),
        IpcCommand::MoveTab { id, to_index } => dispatch_tabs::move_tab(state, chrome, &id, to_index),
        IpcCommand::ToggleTabMute { id } => {
            if let Some(tab) = state.tabs.iter_mut().find(|t| t.id == id) {
                if let Some(wv) = &tab.webview {
                    if let Some(muted) = crate::webview_tab_events::toggle_tab_mute(wv) {
                        tab.is_muted = muted;
                        state.push_state(chrome);
                    }
                }
            }
        }
        IpcCommand::SetZoom { delta, reset } => {
            let next = if reset {
                100u16
            } else {
                (state.settings.text_zoom_percent as i16 + delta).clamp(50, 200) as u16
            };
            state.settings.text_zoom_percent = next;
            let _ = state.store.save_settings(&state.settings);
            for tab in &state.tabs {
                if let Some(wv) = &tab.webview {
                    webview_ops::set_zoom(wv, next);
                }
            }
            state.push_state(chrome);
        }
        IpcCommand::FindInPage { query, forward } => {
            if let Some(tab) = state.active_tab() {
                if let Some(wv) = &tab.webview {
                    crate::webview_tab_events::find_in_page(
                        wv,
                        &query,
                        forward.unwrap_or(true),
                        proxy,
                    );
                }
            }
        }
        IpcCommand::ClearFindInPage => {
            if let Some(tab) = state.active_tab() {
                if let Some(wv) = &tab.webview {
                    crate::webview_tab_events::clear_find_in_page(wv);
                }
            }
        }
        IpcCommand::ToggleTheme => {
            state.settings.theme_mode = if state.effective_dark() {
                ThemeMode::Light
            } else {
                ThemeMode::Dark
            };
            let _ = state.store.save_settings(&state.settings);
            apply_color_scheme_to_tabs(state, window, chrome);
            state.push_state(chrome);
        }
        IpcCommand::SetThemeMode { mode } => {
            state.settings.theme_mode = match mode.as_str() {
                "light" => ThemeMode::Light,
                "dark" => ThemeMode::Dark,
                _ => ThemeMode::System,
            };
            let _ = state.store.save_settings(&state.settings);
            apply_color_scheme_to_tabs(state, window, chrome);
            state.push_state(chrome);
        }
        IpcCommand::SetSearchEngine { engine } => {
            if let Some(parsed) = SearchEngine::from_id(&engine) {
                let label = parsed.label();
                state.settings.search_engine = parsed;
                let _ = state.store.save_settings(&state.settings);
                state.push_state(chrome);
                toast(chrome, &format!("Search engine set to {label}"));
            }
        }
        IpcCommand::ToggleAdblock => {
            let next = !state.adblock.is_enabled();
            state.adblock.set_enabled(next);
            state.settings.adblock_enabled = next;
            let _ = state.store.save_settings(&state.settings);
            apply_adblock_state_to_tabs(state, next);
            state.push_state(chrome);
            toast(
                chrome,
                if next {
                    "Ad blocker enabled"
                } else {
                    "Ad blocker paused"
                },
            );
        }
        IpcCommand::ToggleSiteAdblock { host } => {
            if let Some(norm) = crate::site_controls::normalize_site_host(&host) {
                if let Some(pos) = state
                    .settings
                    .adblock_allowlist
                    .iter()
                    .position(|h| h == &norm)
                {
                    state.settings.adblock_allowlist.remove(pos);
                    toast(chrome, &format!("Ad blocker enabled for {norm}"));
                } else {
                    state.settings.adblock_allowlist.push(norm.clone());
                    toast(chrome, &format!("Ad blocker paused for {norm}"));
                }
                state
                    .adblock
                    .set_allowlist(state.settings.adblock_allowlist.iter().cloned());
                let _ = state.store.save_settings(&state.settings);
                if let Some(tab) = state.active_tab() {
                    if let Some(wv) = &tab.webview {
                        let _ = wv.evaluate_script("location.reload();");
                    }
                }
                state.push_state(chrome);
            }
        }
        IpcCommand::RefreshFilters => {
            let engine = state.adblock.clone();
            let proxy_bg = proxy.clone();
            tokio::spawn(crate::filter_update::force_refresh(engine, proxy_bg));
            toast(chrome, "Updating ad-block filter lists…");
        }
        IpcCommand::RemoveSitePermission { host, kind } => {
            if let Some(perms) = state.settings.site_permissions.get_mut(&host) {
                perms.remove(&kind);
                if perms.is_empty() {
                    state.settings.site_permissions.remove(&host);
                }
                let _ = state.store.save_settings(&state.settings);
                state.push_state(chrome);
                toast(chrome, &format!("Cleared {kind} permission for {host}"));
            }
        }
        IpcCommand::ResolvePermission {
            id,
            host,
            kind,
            allow,
            remember,
        } => {
            crate::site_controls::resolve_permission(id, allow);
            if remember {
                if let Some(norm) = crate::site_controls::normalize_site_host(&host) {
                    state
                        .settings
                        .site_permissions
                        .entry(norm)
                        .or_default()
                        .insert(kind, allow);
                    let _ = state.store.save_settings(&state.settings);
                }
            }
        }
        IpcCommand::ToggleBookmarksBar => {
            state.settings.bookmarks_bar_enabled = !state.settings.bookmarks_bar_enabled;
            let _ = state.store.save_settings(&state.settings);
            state.sync_layout(window, chrome);
            state.push_state(chrome);
        }
        IpcCommand::SaveBookmark {
            title,
            url,
            add_to_shortcut_bar,
            save_to_bookmarks,
            shortcut_title,
        } => {
            if url.starts_with("http://") || url.starts_with("https://") {
                if save_to_bookmarks {
                    let clean_title = if title.trim().is_empty() {
                        crate::state::compact_title(&url)
                    } else {
                        title.trim().to_string()
                    };
                    let _ = state.store.add_bookmark(&dab_core::Bookmark::new(
                        clean_title,
                        url.clone(),
                        "Bookmarks",
                        None,
                    ));
                } else {
                    let _ = state.store.remove_bookmark_by_url(&url);
                }

                if add_to_shortcut_bar {
                    // Allow intentionally empty shortcut titles for an icon-only shortcut bar.
                    let sc_title = shortcut_title.unwrap_or_default().trim().to_string();
                    if let Some(existing) = state
                        .settings
                        .quick_links
                        .iter_mut()
                        .find(|l| same_page_url(&l.url, &url))
                    {
                        existing.title = sc_title;
                        let kept_id = existing.id.clone();
                        state
                            .settings
                            .quick_links
                            .retain(|l| l.id == kept_id || !same_page_url(&l.url, &url));
                    } else {
                        state
                            .settings
                            .quick_links
                            .push(dab_core::QuickLink::new(sc_title, url.clone()));
                    }
                    let _ = state.store.save_settings(&state.settings);
                } else {
                    let before = state.settings.quick_links.len();
                    state
                        .settings
                        .quick_links
                        .retain(|l| !same_page_url(&l.url, &url));
                    if state.settings.quick_links.len() != before {
                        let _ = state.store.save_settings(&state.settings);
                    }
                }

                let msg = match (save_to_bookmarks, add_to_shortcut_bar) {
                    (true, true) => "Saved to Bookmarks & Shortcut bar",
                    (true, false) => "Saved to Bookmarks",
                    (false, true) => "Saved to Shortcut bar",
                    (false, false) => "Removed",
                };
                toast(chrome, msg);
                state.push_state(chrome);
            }
        }
        IpcCommand::RemoveSavedPage { url } => {
            let _ = state.store.remove_bookmark_by_url(&url);
            let before = state.settings.quick_links.len();
            state
                .settings
                .quick_links
                .retain(|l| !same_page_url(&l.url, &url));
            if state.settings.quick_links.len() != before {
                let _ = state.store.save_settings(&state.settings);
            }
            state.push_state(chrome);
            toast(chrome, "Removed from Bookmarks & Shortcut bar");
        }
        IpcCommand::ToggleBookmark => {
            let can_bookmark = state
                .active_tab()
                .is_some_and(|t| !t.is_home && t.url.starts_with("http"));
            if can_bookmark {
                let added = state.toggle_bookmark_active();
                toast(
                    chrome,
                    if added {
                        "Bookmark added"
                    } else {
                        "Bookmark removed"
                    },
                );
            }
            state.push_state(chrome);
        }
        IpcCommand::RemoveBookmark { url } => {
            let _ = state.store.remove_bookmark_by_url(&url);
            state.push_state(chrome);
            toast(chrome, "Bookmark removed");
        }
        IpcCommand::RemoveHistory { url } => {
            let _ = state.store.remove_history_by_url(&url);
            state.push_state(chrome);
        }
        IpcCommand::ClearHistory => {
            let _ = state.store.clear_history();
            state.push_state(chrome);
            toast(chrome, "Browsing history cleared");
        }
        IpcCommand::AddQuickLink { title, url } => {
            if let Some(link) = normalize_quick_link(&title, &url) {
                if let Some(existing) = state
                    .settings
                    .quick_links
                    .iter_mut()
                    .find(|l| same_page_url(&l.url, &link.url))
                {
                    existing.title = link.title;
                } else {
                    state.settings.quick_links.push(link);
                }
                let _ = state.store.save_settings(&state.settings);
                state.push_state(chrome);
                toast(chrome, "Quick link added");
            } else {
                toast(chrome, "Enter a valid website address");
            }
        }
        IpcCommand::UpdateQuickLink { id, title, url } => {
            if let Some(normalized) = normalize_quick_link(&title, &url) {
                if let Some(pos) = state.settings.quick_links.iter().position(|l| l.id == id) {
                    state.settings.quick_links[pos].title = normalized.title;
                    state.settings.quick_links[pos].url = normalized.url.clone();
                    // Remove any other entry that now points to the same normalized URL.
                    state
                        .settings
                        .quick_links
                        .retain(|l| l.id == id || !same_page_url(&l.url, &normalized.url));
                    let _ = state.store.save_settings(&state.settings);
                    state.push_state(chrome);
                    toast(chrome, "Shortcut updated");
                }
            } else {
                toast(chrome, "Enter a valid website address");
            }
        }
        IpcCommand::RemoveQuickLink { id } => {
            state.settings.quick_links.retain(|l| l.id != id);
            let _ = state.store.save_settings(&state.settings);
            state.push_state(chrome);
        }
        IpcCommand::UpdateSetting { key, value } => match apply_setting(state, &key, &value) {
            Ok(message) => {
                let _ = state.store.save_settings(&state.settings);
                state.push_state(chrome);
                if let Some(msg) = message {
                    toast(chrome, &msg);
                }
            }
            Err(message) => toast(chrome, &message),
        },
        IpcCommand::DetectBrowsers => {
            state.detected_browsers = detect_installed_browsers();
            if let Ok(json) = serde_json::to_string(&state.detected_browsers) {
                let _ = chrome.evaluate_script(&format!("window.__dabShowBrowsers({json});"));
            }
        }
        IpcCommand::ImportBrowser {
            browser_id,
            bookmarks,
            history,
        } => {
            if let Some(browser) = state.detected_browsers.iter().find(|b| b.id == browser_id) {
                if let Ok(summary) =
                    import_from_browser(&state.store, browser, bookmarks, history, 500)
                {
                    if let Ok(json) = serde_json::to_string(&summary) {
                        let _ = chrome.evaluate_script(&format!("window.__dabImportDone({json});"));
                    }
                    state.push_state(chrome);
                }
            }
        }
        cmd @ (IpcCommand::StartDownload { .. }
        | IpcCommand::ProbeDownload { .. }
        | IpcCommand::StartMuxedDownload { .. }
        | IpcCommand::CancelDownload { .. }
        | IpcCommand::RemoveDownload { .. }
        | IpcCommand::ListDownloads
        | IpcCommand::OpenDownloadsDir
        | IpcCommand::OpenDownloadedFile { .. }
        | IpcCommand::AddTorrent { .. }
        | IpcCommand::InspectTorrent { .. }
        | IpcCommand::ToggleTorrent { .. }
        | IpcCommand::RemoveTorrent { .. }
        | IpcCommand::ListTorrentFiles { .. }
        | IpcCommand::SetTorrentFiles { .. }
        | IpcCommand::OpenTorrentFile { .. }
        | IpcCommand::ListTorrents
        | IpcCommand::OpenTorrentsDir
        | IpcCommand::YtFetch { .. }) => {
            handle_download_command(state, chrome, proxy, cmd);
        }
        IpcCommand::OpenExternalLink { url } => {
            let trimmed = url.trim();
            if is_external_scheme(trimmed)
                && !trimmed.to_ascii_lowercase().starts_with("javascript:")
            {
                webview_ops::open_external(trimmed);
            }
        }
        IpcCommand::ExportBackup { sections, password } => {
            match backup::export_backup(state, &sections, password.as_deref()) {
                Ok(path) => toast(chrome, &format!("Backup saved to {path}")),
                Err(e) if e.is_empty() => {}
                Err(e) => toast(chrome, &format!("Backup failed: {e}")),
            }
        }
        IpcCommand::ImportBackup { password, path } => {
            match backup::import_backup(state, password.as_deref(), path.as_deref()) {
                Ok(message) => {
                    state.push_state(chrome);
                    toast(chrome, &message);
                }
                Err(e) if e.is_empty() => {}
                Err(e) => toast(chrome, &e),
            }
        }
        IpcCommand::ClearBrowsingData {
            range,
            history,
            cookies,
            cache,
        } => {
            let cutoff = match range.as_str() {
                "hour" => Some(now_unix() - 3600),
                "24h" => Some(now_unix() - 86_400),
                "7d" => Some(now_unix() - 7 * 86_400),
                "4w" => Some(now_unix() - 28 * 86_400),
                _ => None,
            };
            if history {
                let _ = state.store.clear_history_range(cutoff);
            }
            if cookies || cache {
                let ok = webview_ops::clear_webview_data(chrome, cookies, cache);
                if !ok {
                    toast(
                        chrome,
                        "WebView2 could not clear the selected data on this runtime",
                    );
                }
            }
            state.push_state(chrome);
            toast(chrome, "Browsing data cleared");
        }
        IpcCommand::PrintPage => {
            if let Some(wv) = active_webview(state) {
                if !webview_ops::print_page(wv) {
                    toast(chrome, "Print dialog is unavailable right now");
                }
            }
        }
        IpcCommand::SavePageAsPdf => {
            let title = state
                .active_tab()
                .map(|t| t.title.clone())
                .filter(|t| !t.is_empty())
                .unwrap_or_else(|| "page".into());
            let safe = title
                .chars()
                .map(|c| match c {
                    '<' | '>' | ':' | '"' | '/' | '\\' | '|' | '?' | '*' => ' ',
                    c if c.is_control() => ' ',
                    c => c,
                })
                .collect::<String>();
            let default_name = format!("{}.pdf", safe.trim());
            let Some(path) = rfd::FileDialog::new()
                .add_filter("PDF Document", &["pdf"])
                .set_file_name(&default_name)
                .save_file()
            else {
                return;
            };
            let result = active_webview(state)
                .ok_or_else(|| "No page open to export".to_string())
                .and_then(|wv| webview_ops::save_pdf(wv, &path));
            match result {
                Ok(()) => toast(chrome, &format!("Saving PDF to {}", path.display())),
                Err(e) => toast(chrome, &format!("Could not save PDF: {e}")),
            }
        }
        IpcCommand::WindowMinimize => window.set_minimized(true),
        IpcCommand::WindowToggleMaximize => {
            let maximized = !window.is_maximized();
            window.set_maximized(maximized);
            state.window_maximized = window.is_maximized();
            state.sync_layout(window, chrome);
            state.push_state(chrome);
        }
        IpcCommand::WindowToggleFullscreen => {
            if window.fullscreen().is_some() {
                window.set_fullscreen(None);
                state.window_fullscreen = false;
            } else {
                window.set_fullscreen(Some(Fullscreen::Borderless(None)));
                state.window_fullscreen = true;
            }
            state.sync_layout(window, chrome);
            state.push_state(chrome);
        }
        IpcCommand::WindowClose => {
            state.save_session();
            let _ = proxy.send_event(AppEvent::CloseWindow);
        }
        IpcCommand::WindowDrag => {
            let _ = window.drag_window();
        }
    }
}
