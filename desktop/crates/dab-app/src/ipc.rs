use crate::backup;
use crate::state::{compact_title, now_unix, AppEvent, AppState, Tab};
use crate::webview_ops;
use dab_core::{
    resolve_omnibox_input_with_safe, AppLinksMode, DnsProvider, DownloadSortBy, HistoryEntry,
    QuickLink, SafeSearch, SearchEngine, StartupMode, TabAutoClose, ThemeMode, ToolbarPosition,
};
use dab_downloader::DownloadStatus;
use dab_importer::{detect_installed_browsers, import_from_browser};
use serde::Deserialize;
use std::path::Path;
use tao::dpi::{LogicalPosition, LogicalSize};
use tao::event_loop::EventLoopProxy;
use tao::window::{Fullscreen, Window};
use wry::{Rect, WebView, WebViewBuilder};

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
    ResolvePermission {
        id: u64,
        host: String,
        kind: String,
        allow: bool,
        #[serde(default)]
        remember: bool,
    },
    ToggleBookmark,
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
        IpcCommand::SwitchTab { id } => {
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
        IpcCommand::CloseTab { id } => {
            state.close_tab(&id);
            ensure_active_webview(state, window, proxy);
            state.sync_layout(window, chrome);
            state.push_state(chrome);
            state.save_session();
        }
        IpcCommand::CloseActiveTab => {
            let id = state.active_tab_id.clone();
            state.close_tab(&id);
            ensure_active_webview(state, window, proxy);
            state.sync_layout(window, chrome);
            state.push_state(chrome);
            state.save_session();
        }
        IpcCommand::ReopenClosedTab => {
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
        IpcCommand::DuplicateTab { id } => {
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
        IpcCommand::TogglePinTab { id } => {
            if let Some(pos) = state.tabs.iter().position(|t| t.id == id) {
                let mut tab = state.tabs.remove(pos);
                tab.is_pinned = !tab.is_pinned;
                let pin_count = state.tabs.iter().filter(|t| t.is_pinned).count();
                if tab.is_pinned {
                    state.tabs.insert(pin_count, tab);
                } else {
                    state.tabs.insert(pin_count, tab);
                }
                state.push_state(chrome);
                state.save_session();
            }
        }
        IpcCommand::CloseOtherTabs { id } => {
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
        IpcCommand::CloseTabsToRight { id } => {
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
        IpcCommand::MoveTab { id, to_index } => {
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
                state.settings.quick_links.push(link);
                let _ = state.store.save_settings(&state.settings);
                state.push_state(chrome);
                toast(chrome, "Quick link added");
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
        IpcCommand::StartDownload {
            url,
            connections,
            file_name,
            video_id,
            force,
        } => {
            let connections = connections
                .filter(|n| *n > 0)
                .unwrap_or(state.settings.download_parts)
                .clamp(1, 16);
            if state.settings.download_confirm_direct && !force.unwrap_or(false) {
                prompt_download_confirm(
                    state,
                    chrome,
                    proxy,
                    serde_json::json!({
                        "kind": "direct",
                        "url": url,
                        "connections": connections,
                        "file_name": file_name,
                        "video_id": video_id,
                    }),
                );
            } else {
                queue_download_with_n_solver(
                    state,
                    chrome,
                    proxy,
                    url,
                    connections,
                    file_name,
                    video_id,
                );
            }
        }
        IpcCommand::ProbeDownload { url } => {
            if url.starts_with("http://") || url.starts_with("https://") {
                crate::download_probe::spawn_http_probe(
                    proxy.clone(),
                    url,
                    state.downloader.default_dir().to_path_buf(),
                );
            }
        }
        IpcCommand::StartMuxedDownload {
            video_url,
            audio_url,
            file_name,
            video_id: _,
        } => {
            // `yt_fetch` already attaches a visitorData-bound `&pot=` to gvs_pot clients.
            start_muxed_internal(state, chrome, &video_url, &audio_url, &file_name);
        }
        IpcCommand::CancelDownload { id } => {
            let _ = state.downloader.cancel(&id);
            push_downloads(state, chrome);
            state.push_state(chrome);
        }
        IpcCommand::RemoveDownload { id } => {
            let _ = state.downloader.remove(&id);
            push_downloads(state, chrome);
            state.push_state(chrome);
        }
        IpcCommand::ListDownloads => push_downloads(state, chrome),
        IpcCommand::OpenDownloadsDir => open_folder(state.downloader.default_dir()),
        IpcCommand::OpenDownloadedFile { id } => {
            if let Some(item) = state.downloader.list().into_iter().find(|d| d.id == id) {
                if item.status == DownloadStatus::Completed && item.save_path.exists() {
                    open_file(&item.save_path);
                } else {
                    toast(chrome, "File is not ready yet");
                }
            }
        }
        IpcCommand::AddTorrent {
            source,
            force,
            file_indices,
        } => {
            if state.settings.download_confirm_torrent && !force.unwrap_or(false) {
                prompt_download_confirm(
                    state,
                    chrome,
                    proxy,
                    serde_json::json!({ "kind": "torrent", "source": source }),
                );
            } else {
                add_torrent_internal(state, chrome, &source, file_indices);
            }
        }
        IpcCommand::InspectTorrent { source } => {
            spawn_torrent_inspect(state, proxy.clone(), source);
        }
        IpcCommand::ToggleTorrent { id } => {
            if let Ok(paused) = state.torrents.toggle_pause(&id) {
                toast(
                    chrome,
                    if paused {
                        "Torrent paused"
                    } else {
                        "Torrent resumed"
                    },
                );
            }
            push_torrents(state, chrome);
            state.push_state(chrome);
        }
        IpcCommand::RemoveTorrent { id, delete_files } => {
            let _ = state.torrents.remove(&id, delete_files);
            push_torrents(state, chrome);
            state.push_state(chrome);
        }
        IpcCommand::ListTorrentFiles { id, silent } => {
            match state.torrents.list_files(&id) {
                Ok(files) => {
                    if let Ok(json) = serde_json::to_string(&serde_json::json!({ "id": id, "files": files })) {
                        let _ = chrome.evaluate_script(&format!("window.__dabShowTorrentFiles && window.__dabShowTorrentFiles({json});"));
                    }
                }
                Err(e) if !silent => toast(chrome, &format!("Could not list torrent files: {e}")),
                Err(_) => {}
            }
        }
        IpcCommand::SetTorrentFiles { id, file_indices } => {
            if let Err(e) = state.torrents.set_selected_files(&id, file_indices) {
                toast(chrome, &format!("Could not update torrent files: {e}"));
            }
        }
        IpcCommand::OpenTorrentFile { id, file_index } => {
            match state.torrents.get_file_path(&id, file_index) {
                Ok(path) if path.exists() => open_file(&path),
                Ok(_) => toast(chrome, "File has not been downloaded yet"),
                Err(e) => toast(chrome, &format!("Could not open torrent file: {e}")),
            }
        }
        IpcCommand::ListTorrents => push_torrents(state, chrome),
        IpcCommand::OpenTorrentsDir => open_folder(state.torrents.output_dir()),
        IpcCommand::YtFetch { url } => {
            let proxy = proxy.clone();
            tokio::spawn(async move {
                let vd = match dab_yt::extract_video_id_pub(&url) {
                    Some(vid) => dab_yt::pot_jnn::fetch_visitor_data(&vid).await.ok(),
                    None => None,
                };
                let _ = proxy.send_event(AppEvent::YtVisitorReady {
                    url,
                    visitor_data: vd,
                });
            });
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

pub fn handle_app_event(
    state: &mut AppState,
    window: &Window,
    chrome: &WebView,
    event: AppEvent,
    proxy: &EventLoopProxy<AppEvent>,
) {
    match event {
        AppEvent::StateDirty => state.push_state(chrome),
        AppEvent::AdblockCountUpdated => {
            let count = state.adblock.blocked_count();
            let _ = chrome.evaluate_script(&format!(
                "window.__dabUpdateBlocked && window.__dabUpdateBlocked({count});"
            ));
        }
        AppEvent::AdblockDecision { id, blocked } => {
            crate::adblock_hook::apply_decision(id, blocked, proxy);
        }
        AppEvent::TabNavigation { tab_id, url } => {
            if state.update_tab_navigation(&tab_id, &url) {
                if tab_id == state.active_tab_id {
                    state.save_session();
                }
                state.push_state(chrome);
            }
            inject_cosmetic_for_tab(state, &tab_id, &url);
        }
        AppEvent::TabTitle { tab_id, title } => {
            if state.update_tab_title(&tab_id, &title) {
                if tab_id == state.active_tab_id {
                    state.save_session();
                }
                state.push_state(chrome);
            }
        }
        AppEvent::TabLoading { tab_id, loading } => {
            if let Some(tab) = state.tabs.iter_mut().find(|t| t.id == tab_id) {
                if tab.is_loading != loading {
                    tab.is_loading = loading;
                    state.push_state(chrome);
                }
            }
        }
        AppEvent::TabAudio { tab_id, playing } => {
            if let Some(tab) = state.tabs.iter_mut().find(|t| t.id == tab_id) {
                if tab.is_playing_audio != playing {
                    tab.is_playing_audio = playing;
                    state.push_state(chrome);
                }
            }
        }
        AppEvent::TabMuted { tab_id, muted } => {
            if let Some(tab) = state.tabs.iter_mut().find(|t| t.id == tab_id) {
                if tab.is_muted != muted {
                    tab.is_muted = muted;
                    state.push_state(chrome);
                }
            }
        }
        AppEvent::PermissionRequested { id, host, kind } => {
            if let Some(saved) = state
                .settings
                .site_permissions
                .get(&host)
                .and_then(|m| m.get(&kind))
                .copied()
            {
                crate::site_controls::resolve_permission(id, saved);
                return;
            }
            if let Ok(payload) = serde_json::to_string(&serde_json::json!({
                "id": id,
                "host": host,
                "kind": kind,
            })) {
                state.overlay_open = true;
                state.sync_layout(window, chrome);
                let _ = chrome.evaluate_script(&format!("window.__dabShowPermission({payload});"));
            }
        }
        AppEvent::OpenNewPrivateTab { url } => {
            if url.trim().is_empty() || url == "about:blank" {
                return;
            }
            let resolved = resolve_omnibox_input_with_safe(
                &url,
                &state.settings.search_engine,
                state.settings.safe_search,
            );
            state.overlay_open = false;
            let tab = Tab::loading(resolved.clone(), compact_title(&resolved), true);
            let new_id = tab.id.clone();
            state.tabs.push(tab);
            state.active_tab_id = new_id;
            ensure_active_webview(state, window, proxy);
            state.sync_layout(window, chrome);
            state.push_state(chrome);
        }
        AppEvent::OpenNewTab { url } => {
            if url.trim().is_empty() || url == "about:blank" {
                return;
            }
            let resolved = resolve_omnibox_input_with_safe(
                &url,
                &state.settings.search_engine,
                state.settings.safe_search,
            );
            state.overlay_open = false;
            let tab = Tab::loading(resolved.clone(), compact_title(&resolved), false);
            let _ = state.store.upsert_history(&HistoryEntry::new(
                compact_title(&resolved),
                &resolved,
                1,
                now_unix(),
                None,
            ));
            state.active_tab_id = tab.id.clone();
            state.tabs.push(tab);
            let idx = state.tabs.len() - 1;
            ensure_tab_webview(state, window, idx, proxy);
            state.sync_layout(window, chrome);
            state.push_state(chrome);
            state.save_session();
        }
        AppEvent::YtFetched { payload } => {
            let _ = chrome.evaluate_script(&format!("window.__dabYtResult({payload});"));
        }
        AppEvent::ExternalLink { url } => match state.settings.app_links_mode {
            AppLinksMode::Always => webview_ops::open_external(&url),
            AppLinksMode::Browser => {
                toast(
                    chrome,
                    "External app links are blocked by Settings > App links",
                );
            }
            AppLinksMode::Prompt => {
                if let Ok(json) = serde_json::to_string(&url) {
                    let _ =
                        chrome.evaluate_script(&format!("window.__dabExternalLinkPrompt({json});"));
                }
            }
        },
        AppEvent::AddTorrent { source } => {
            if state.settings.download_confirm_torrent {
                prompt_download_confirm(
                    state,
                    chrome,
                    proxy,
                    serde_json::json!({ "kind": "torrent", "source": source }),
                );
            } else {
                add_torrent_internal(state, chrome, &source, None);
            }
        }
        AppEvent::TorrentInspected { payload } => {
            let _ =
                chrome.evaluate_script(&format!("window.__dabUpdateTorrentInspect({payload});"));
        }
        AppEvent::PageDownload { url } => {
            let connections = state.settings.download_parts.clamp(1, 16) as u8;
            if state.settings.download_confirm_direct {
                prompt_download_confirm(
                    state,
                    chrome,
                    proxy,
                    serde_json::json!({
                        "kind": "direct",
                        "url": url,
                        "connections": connections,
                        "file_name": null,
                    }),
                );
            } else {
                start_download_internal(state, chrome, &url, connections, None);
            }
        }
        AppEvent::DownloadProbed { payload } => {
            let _ =
                chrome.evaluate_script(&format!("window.__dabUpdateDownloadProbe({payload});"));
        }
        AppEvent::NJobPrepared { id, modules, call } => {
            state.n_solver.submit(window, proxy, id, &modules, call);
        }
        AppEvent::NSolverReady => {
            state.n_solver.mark_ready_and_flush();
        }
        AppEvent::NSolved { id, raw } => {
            if let Some(pending) = state.n_solver.take_pending(&id) {
                let final_url = match dab_yt::n_challenge::parse_solver_response(&raw) {
                    Ok(map) => {
                        if let Some(solved) = map.get(&pending.challenge) {
                            state.n_solver.cache_solution(
                                &pending.video_id,
                                &pending.challenge,
                                solved.clone(),
                            );
                            dab_yt::n_challenge::replace_n_param(&pending.url, solved)
                        } else {
                            pending.url
                        }
                    }
                    Err(_) => pending.url,
                };
                start_download_internal(
                    state,
                    chrome,
                    &final_url,
                    pending.connections,
                    pending.file_name,
                );
            }
        }
        AppEvent::Ipc(raw) => handle_command(state, window, chrome, &raw, proxy),
        AppEvent::YtVisitorReady { url, visitor_data } => {
            if let Some(vd) = visitor_data {
                if let Some(pot) = state.po_token.cached(&vd).map(str::to_string) {
                    spawn_yt_fetch(proxy.clone(), url, Some(vd), Some(pot));
                } else {
                    state.po_token.request_mint(
                        window,
                        proxy,
                        vd.clone(),
                        crate::po_token::PendingPotJob::Fetch {
                            url,
                            visitor_data: vd,
                        },
                    );
                }
            } else {
                spawn_yt_fetch(proxy.clone(), url, None, None);
            }
        }
        AppEvent::PotCreateReady { data_json } => {
            state.po_token.on_create_ready(&data_json);
        }
        AppEvent::PotIntegrityReady {
            token_bytes,
            ttl_secs,
        } => {
            state.po_token.on_integrity_ready(&token_bytes, ttl_secs);
        }
        AppEvent::PotSessionReady => {
            state.po_token.on_session_ready();
        }
        AppEvent::PotMinted { video_id, pot } => {
            let jobs = state.po_token.take_minted(&video_id, pot.clone());
            dispatch_pot_jobs(state, chrome, proxy, jobs, pot.as_deref());
        }
        AppEvent::PotFailed => {
            let jobs = state.po_token.fail_all();
            dispatch_pot_jobs(state, chrome, proxy, jobs, None);
        }
        AppEvent::CloseWindow => {}
    }
}

fn apply_startup(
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

fn apply_setting(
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

fn apply_adblock_state_to_tabs(state: &AppState, enabled: bool) {
    let script = format!("window.__dabSetAdblockEnabled && window.__dabSetAdblockEnabled({enabled});");
    for tab in &state.tabs {
        if let Some(wv) = &tab.webview {
            let _ = wv.evaluate_script(&script);
        }
    }
}

fn open_new_tab(state: &mut AppState, window: &Window, chrome: &WebView, is_private: bool) {
    state.pause_active_media();
    state.overlay_open = false;
    let tab = Tab::home(is_private);
    state.active_tab_id = tab.id.clone();
    state.tabs.push(tab);
    state.sync_layout(window, chrome);
    state.push_state(chrome);
    state.save_session();
}

fn go_home(state: &mut AppState, window: &Window, chrome: &WebView) {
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

fn open_internal_tab(state: &mut AppState, window: &Window, chrome: &WebView, raw_url: &str) {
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

fn navigate_active(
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

fn ensure_active_webview(state: &mut AppState, window: &Window, proxy: &EventLoopProxy<AppEvent>) {
    if let Some(idx) = state.tabs.iter().position(|t| t.id == state.active_tab_id) {
        ensure_tab_webview(state, window, idx, proxy);
    }
}

fn ensure_tab_webview(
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
        crate::adblock_hook::install(&wv, adblock_for_hook, proxy.clone());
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

fn queue_download_with_n_solver(
    state: &mut AppState,
    chrome: &WebView,
    proxy: &EventLoopProxy<AppEvent>,
    url: String,
    connections: u8,
    file_name: Option<String>,
    video_id: Option<String>,
) {
    if url.contains("googlevideo.com/") {
        let extracted_n = dab_yt::n_challenge::extract_n_param(&url);
        eprintln!(
            "[dab-yt] download requested: video_id={:?}, has_n={}, has_pot={}",
            video_id,
            extracted_n.is_some(),
            url.contains("pot=")
        );
        if let (Some(vid), Some(challenge)) = (video_id, extracted_n) {
            if let Some(solved) = state.n_solver.cached_solution(&vid, &challenge) {
                let rewritten = dab_yt::n_challenge::replace_n_param(&url, solved);
                start_download_internal(state, chrome, &rewritten, connections, file_name);
                return;
            }
            let job_id = uuid::Uuid::new_v4().to_string();
            state.n_solver.store_pending(
                job_id.clone(),
                crate::n_solver::PendingYtDownload {
                    url,
                    challenge: challenge.clone(),
                    video_id: vid.clone(),
                    connections,
                    file_name,
                },
            );
            toast(chrome, "Preparing YouTube stream…");
            crate::n_solver::spawn_prepare_job(job_id, vid, challenge, proxy.clone());
            return;
        }
    }
    start_download_internal(state, chrome, &url, connections, file_name);
}

fn start_muxed_internal(
    state: &AppState,
    chrome: &WebView,
    video_url: &str,
    audio_url: &str,
    file_name: &str,
) {
    match state
        .downloader
        .start_muxed_download(video_url, audio_url, file_name)
    {
        Ok(item) => toast(chrome, &format!("Downloading & muxing {}", item.file_name)),
        Err(e) => toast(chrome, &format!("Download failed: {e}")),
    }
    push_downloads(state, chrome);
    state.push_state(chrome);
}

fn supports_gvs_pot(url: &str) -> bool {
    // Mirrors Android youtube_downloader.dart: only IOS and ANDROID (not ANDROID_VR / VISIONOS).
    url.contains("c=IOS") || (url.contains("c=ANDROID") && !url.contains("c=ANDROID_VR"))
}

fn spawn_yt_fetch(
    proxy: EventLoopProxy<AppEvent>,
    url: String,
    visitor_data: Option<String>,
    po_token: Option<String>,
) {
    tokio::spawn(async move {
        let payload = match dab_yt::fetch_with_tokens(
            &url,
            visitor_data.as_deref(),
            po_token.as_deref(),
        )
        .await
        {
            Ok(video) => serde_json::json!({ "ok": true, "video": video }),
            Err(e) => serde_json::json!({ "ok": false, "error": e.to_string() }),
        };
        let payload = serde_json::to_string(&payload).unwrap_or_else(|_| "{}".into());
        let _ = proxy.send_event(AppEvent::YtFetched { payload });
    });
}

fn dispatch_pot_jobs(
    state: &AppState,
    chrome: &WebView,
    proxy: &EventLoopProxy<AppEvent>,
    jobs: Vec<crate::po_token::PendingPotJob>,
    pot: Option<&str>,
) {
    for job in jobs {
        match job {
            crate::po_token::PendingPotJob::Fetch { url, visitor_data } => {
                spawn_yt_fetch(
                    proxy.clone(),
                    url,
                    Some(visitor_data),
                    pot.map(str::to_string),
                );
            }
            crate::po_token::PendingPotJob::Single {
                url,
                connections,
                file_name,
            } => {
                let final_url = match pot {
                    Some(p) if supports_gvs_pot(&url) => dab_yt::pot_jnn::append_pot_param(&url, p),
                    _ => url,
                };
                start_download_internal(state, chrome, &final_url, connections, file_name);
            }
            crate::po_token::PendingPotJob::Muxed {
                video_url,
                audio_url,
                file_name,
            } => {
                let (v, a) = match pot {
                    Some(p) if supports_gvs_pot(&video_url) => (
                        dab_yt::pot_jnn::append_pot_param(&video_url, p),
                        dab_yt::pot_jnn::append_pot_param(&audio_url, p),
                    ),
                    _ => (video_url, audio_url),
                };
                start_muxed_internal(state, chrome, &v, &a, &file_name);
            }
        }
    }
}

fn start_download_internal(
    state: &AppState,
    chrome: &WebView,
    url: &str,
    connections: u8,
    file_name: Option<String>,
) {
    match state
        .downloader
        .start_download_named(url, connections, file_name)
    {
        Ok(item) => toast(chrome, &format!("Downloading {}", item.file_name)),
        Err(e) => toast(chrome, &format!("Download failed: {e}")),
    }
    push_downloads(state, chrome);
    state.push_state(chrome);
}

fn add_torrent_internal(
    state: &AppState,
    chrome: &WebView,
    source: &str,
    only_files: Option<Vec<usize>>,
) {
    match state.torrents.add_magnet_with_files(source, only_files) {
        Ok(item) => toast(chrome, &format!("Added torrent: {}", item.name)),
        Err(e) => toast(chrome, &format!("Could not add torrent: {e}")),
    }
    push_torrents(state, chrome);
    state.push_state(chrome);
}

fn spawn_torrent_inspect(state: &AppState, proxy: EventLoopProxy<AppEvent>, source: String) {
    let mgr = state.torrents.clone();
    tokio::spawn(async move {
        let payload = match mgr.inspect_source(&source).await {
            Ok(info) => serde_json::json!({
                "source": source,
                "ok": true,
                "name": info.name,
                "total_bytes": info.total_bytes,
                "files": info.files,
            }),
            Err(e) => serde_json::json!({
                "source": source,
                "ok": false,
                "error": e.to_string(),
            }),
        };
        let _ = proxy.send_event(AppEvent::TorrentInspected { payload });
    });
}

fn prompt_download_confirm(
    state: &AppState,
    chrome: &WebView,
    proxy: &EventLoopProxy<AppEvent>,
    mut payload: serde_json::Value,
) {
    let is_torrent = payload.get("kind").and_then(|v| v.as_str()) == Some("torrent");
    let save_dir = if is_torrent {
        state.torrents.output_dir().to_path_buf()
    } else {
        state.downloader.default_dir().to_path_buf()
    };
    if let Some((free, total)) = crate::download_probe::disk_space(&save_dir) {
        if let Some(obj) = payload.as_object_mut() {
            obj.insert("disk_free".to_string(), serde_json::json!(free));
            obj.insert("disk_total".to_string(), serde_json::json!(total));
        }
    }
    let _ = chrome.evaluate_script(&format!("window.__dabConfirmDownload({payload});"));
    if is_torrent {
        if let Some(source) = payload.get("source").and_then(|v| v.as_str()) {
            spawn_torrent_inspect(state, proxy.clone(), source.to_string());
        }
    } else if let Some(url) = payload.get("url").and_then(|v| v.as_str()) {
        if url.starts_with("http://") || url.starts_with("https://") {
            crate::download_probe::spawn_http_probe(proxy.clone(), url.to_string(), save_dir);
        }
    }
}

fn active_webview(state: &AppState) -> Option<&WebView> {
    state
        .active_tab()
        .filter(|t| !t.is_home)
        .and_then(|t| t.webview.as_ref())
}

fn inject_cosmetic_for_tab(state: &AppState, tab_id: &str, url: &str) {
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

fn eval_active(state: &AppState, script: &str) {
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

fn push_downloads(state: &AppState, chrome: &WebView) {
    if let Ok(json) = serde_json::to_string(&state.downloader.list()) {
        let _ = chrome.evaluate_script(&format!("window.__dabShowDownloads({json});"));
    }
}

fn push_torrents(state: &AppState, chrome: &WebView) {
    if let Ok(json) = serde_json::to_string(&state.torrents.list()) {
        let _ = chrome.evaluate_script(&format!("window.__dabShowTorrents({json});"));
    }
}

pub fn toast(chrome: &WebView, message: &str) {
    if let Ok(json) = serde_json::to_string(message) {
        let _ = chrome.evaluate_script(&format!("window.__dabToast({json});"));
    }
}

fn normalize_quick_link(title: &str, raw_url: &str) -> Option<QuickLink> {
    let url = raw_url.trim();
    if url.is_empty() {
        return None;
    }
    let normalized = if url.starts_with("http://") || url.starts_with("https://") {
        url.to_string()
    } else if !url.contains(char::is_whitespace)
        && (url.contains('.') || url.starts_with("localhost"))
    {
        format!("https://{url}")
    } else {
        return None;
    };
    let parsed = url::Url::parse(&normalized).ok()?;
    if parsed.host_str().is_none() {
        return None;
    }
    let title = if title.trim().is_empty() {
        parsed
            .host_str()
            .unwrap_or("Quick link")
            .trim_start_matches("www.")
            .to_string()
    } else {
        title.trim().to_string()
    };
    Some(QuickLink::new(title, normalized))
}

pub fn is_external_scheme(url: &str) -> bool {
    let Some(scheme) = url.split(':').next() else {
        return false;
    };
    !scheme.is_empty()
        && scheme
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '+' | '-' | '.'))
}

fn open_folder(path: &Path) {
    webview_ops::open_external(&path.to_string_lossy());
}

fn open_file(path: &Path) {
    webview_ops::open_external(&path.to_string_lossy());
}
