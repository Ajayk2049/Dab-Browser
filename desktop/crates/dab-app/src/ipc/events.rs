use crate::state::{now_unix, AppEvent, AppState};
use crate::webview_ops;
use dab_core::{AppLinksMode, HistoryEntry, resolve_omnibox_input_with_safe};
use tao::event_loop::EventLoopProxy;
use tao::window::Window;
use wry::WebView;

use super::download_ops::{
    add_torrent_internal, dispatch_pot_jobs, prompt_download_confirm, spawn_yt_fetch,
    start_download_internal,
};
use super::helpers::toast;
use super::tab_ops::{ensure_active_webview, ensure_tab_webview, inject_cosmetic_for_tab};
use crate::state::{compact_title, Tab};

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
        AppEvent::AdblockDecision {
            id,
            tab_id,
            host,
            blocked,
        } => {
            if blocked {
                if let Some(tab) = state.tabs.iter_mut().find(|t| t.id == tab_id) {
                    tab.blocked_count = tab.blocked_count.saturating_add(1);
                    if !host.is_empty()
                        && tab.blocked_hosts.len() < 12
                        && !tab.blocked_hosts.iter().any(|h| h == &host)
                    {
                        tab.blocked_hosts.push(host);
                    }
                }
            }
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
        AppEvent::FindResult { active, total } => {
            let _ = chrome.evaluate_script(&format!(
                "window.__dabFindCount && window.__dabFindCount({active}, {total});"
            ));
        }
        AppEvent::TabHistory {
            tab_id,
            can_go_back,
            can_go_forward,
        } => {
            if let Some(tab) = state.tabs.iter_mut().find(|t| t.id == tab_id) {
                if tab.can_go_back != can_go_back || tab.can_go_forward != can_go_forward {
                    tab.can_go_back = can_go_back;
                    tab.can_go_forward = can_go_forward;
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
        AppEvent::Ipc(raw) => super::dispatch::handle_command(state, window, chrome, &raw, proxy),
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
