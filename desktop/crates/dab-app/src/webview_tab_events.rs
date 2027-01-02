use crate::state::AppEvent;
use tao::event_loop::EventLoopProxy;
use wry::WebView;

/// Hooks WebView2 navigation-loading and audio/mute state events for a tab.
#[cfg(target_os = "windows")]
pub fn install_tab_event_hooks(
    webview: &WebView,
    tab_id: String,
    proxy: EventLoopProxy<AppEvent>,
) {
    use webview2_com::{
        HistoryChangedEventHandler, IsDocumentPlayingAudioChangedEventHandler,
        IsMutedChangedEventHandler, NavigationCompletedEventHandler,
        NavigationStartingEventHandler,
    };
    use windows_core::Interface;
    use wry::WebViewExtWindows;

    let controller = webview.controller();
    let Ok(core) = (unsafe { controller.CoreWebView2() }) else {
        return;
    };

    // Loading state: NavigationStarting / NavigationCompleted
    {
        let p = proxy.clone();
        let id = tab_id.clone();
        let handler = NavigationStartingEventHandler::create(Box::new(move |_, _| {
            let _ = p.send_event(AppEvent::TabLoading {
                tab_id: id.clone(),
                loading: true,
            });
            Ok(())
        }));
        let mut token = 0i64;
        unsafe {
            let _ = core.add_NavigationStarting(&handler, &mut token);
        }
    }
    {
        let p = proxy.clone();
        let id = tab_id.clone();
        let handler = NavigationCompletedEventHandler::create(Box::new(move |_, _| {
            let _ = p.send_event(AppEvent::TabLoading {
                tab_id: id.clone(),
                loading: false,
            });
            Ok(())
        }));
        let mut token = 0i64;
        unsafe {
            let _ = core.add_NavigationCompleted(&handler, &mut token);
        }
    }

    // Back / forward availability: HistoryChanged
    {
        let p = proxy.clone();
        let id = tab_id.clone();
        let c = core.clone();
        let handler = HistoryChangedEventHandler::create(Box::new(move |_, _| {
            let mut back = windows::core::BOOL(0);
            let mut fwd = windows::core::BOOL(0);
            let can_go_back = unsafe { c.CanGoBack(&mut back) }.is_ok() && back.as_bool();
            let can_go_forward = unsafe { c.CanGoForward(&mut fwd) }.is_ok() && fwd.as_bool();
            let _ = p.send_event(AppEvent::TabHistory {
                tab_id: id.clone(),
                can_go_back,
                can_go_forward,
            });
            Ok(())
        }));
        let mut token = 0i64;
        unsafe {
            let _ = core.add_HistoryChanged(&handler, &mut token);
        }
    }

    // Audio / mute state (ICoreWebView2_8)
    if let Ok(core8) = core.cast::<webview2_com::Microsoft::Web::WebView2::Win32::ICoreWebView2_8>() {
        {
            let p = proxy.clone();
            let id = tab_id.clone();
            let c8 = core8.clone();
            let handler =
                IsDocumentPlayingAudioChangedEventHandler::create(Box::new(move |_, _| {
                    let mut playing = windows::core::BOOL(0);
                    let is_playing = unsafe { c8.IsDocumentPlayingAudio(&mut playing) }.is_ok()
                        && playing.as_bool();
                    let _ = p.send_event(AppEvent::TabAudio {
                        tab_id: id.clone(),
                        playing: is_playing,
                    });
                    Ok(())
                }));
            let mut token = 0i64;
            unsafe {
                let _ = core8.add_IsDocumentPlayingAudioChanged(&handler, &mut token);
            }
        }
        {
            let p = proxy;
            let id = tab_id;
            let c8 = core8.clone();
            let handler = IsMutedChangedEventHandler::create(Box::new(move |_, _| {
                let mut muted = windows::core::BOOL(0);
                let is_muted =
                    unsafe { c8.IsMuted(&mut muted) }.is_ok() && muted.as_bool();
                let _ = p.send_event(AppEvent::TabMuted {
                    tab_id: id.clone(),
                    muted: is_muted,
                });
                Ok(())
            }));
            let mut token = 0i64;
            unsafe {
                let _ = core8.add_IsMutedChanged(&handler, &mut token);
            }
        }
    }
}

#[cfg(not(target_os = "windows"))]
pub fn install_tab_event_hooks(
    _webview: &WebView,
    _tab_id: String,
    _proxy: EventLoopProxy<AppEvent>,
) {
}

/// Toggles mute state on a WebView2 tab and returns the new muted state.
#[cfg(target_os = "windows")]
pub fn toggle_tab_mute(webview: &WebView) -> Option<bool> {
    use webview2_com::Microsoft::Web::WebView2::Win32::ICoreWebView2_8;
    use windows_core::Interface;
    use wry::WebViewExtWindows;

    let controller = webview.controller();
    let core = unsafe { controller.CoreWebView2() }.ok()?;
    let core8 = core.cast::<ICoreWebView2_8>().ok()?;
    let mut muted = windows::core::BOOL(0);
    unsafe { core8.IsMuted(&mut muted) }.ok()?;
    let next = !muted.as_bool();
    unsafe { core8.SetIsMuted(next) }.ok()?;
    Some(next)
}

#[cfg(not(target_os = "windows"))]
pub fn toggle_tab_mute(_webview: &WebView) -> Option<bool> {
    None
}

/// Finds next/previous match in the page using WebView2's native `window.find`
/// without mutating the page DOM (safe for React/YouTube/GitHub), and returns
/// the match count via `ICoreWebView2::ExecuteScript` (no web-page IPC).
#[cfg(target_os = "windows")]
pub fn find_in_page(
    webview: &WebView,
    query: &str,
    forward: bool,
    proxy: &EventLoopProxy<AppEvent>,
) {
    use webview2_com::ExecuteScriptCompletedHandler;
    use windows_core::HSTRING;
    use wry::WebViewExtWindows;

    let Ok(q_json) = serde_json::to_string(query) else {
        return;
    };
    let backwards = if forward { "false" } else { "true" };
    let script = format!(
        r#"(function(){{
            var q = {q_json};
            if (!q) {{ try {{ window.getSelection().removeAllRanges(); }} catch(_){{}} return "0/0"; }}
            try {{ window.find(q, false, {backwards}, true, false, false, false); }} catch(_){{}}
            try {{
                var text = (document.body && document.body.innerText) || "";
                var lowT = text.toLowerCase(), lowQ = q.toLowerCase();
                var total = 0, pos = 0;
                while (lowQ && (pos = lowT.indexOf(lowQ, pos)) !== -1 && total < 9999) {{
                    total++;
                    pos += lowQ.length;
                }}
                var active = 0;
                var sel = window.getSelection();
                if (sel && sel.rangeCount > 0 && total > 0) {{
                    var pre = document.createRange();
                    pre.selectNodeContents(document.body);
                    pre.setEnd(sel.getRangeAt(0).endContainer, sel.getRangeAt(0).endOffset);
                    var before = pre.toString().toLowerCase();
                    var p = 0;
                    while ((p = before.indexOf(lowQ, p)) !== -1 && active < total) {{
                        active++;
                        p += lowQ.length;
                    }}
                }}
                return active + "/" + total;
            }} catch(_) {{ return "0/0"; }}
        }})();"#
    );
    let Ok(core) = (unsafe { webview.controller().CoreWebView2() }) else {
        return;
    };
    let p = proxy.clone();
    let handler = ExecuteScriptCompletedHandler::create(Box::new(move |_hr, result_json| {
        if let Ok(parsed) = serde_json::from_str::<String>(&result_json) {
            if let Some((a, t)) = parsed.split_once('/') {
                let active = a.parse::<usize>().unwrap_or(0);
                let total = t.parse::<usize>().unwrap_or(0);
                let _ = p.send_event(AppEvent::FindResult { active, total });
            }
        }
        Ok(())
    }));
    let script_h = HSTRING::from(script);
    unsafe {
        let _ = core.ExecuteScript(&script_h, &handler);
    }
}

#[cfg(not(target_os = "windows"))]
pub fn find_in_page(
    webview: &WebView,
    query: &str,
    forward: bool,
    _proxy: &EventLoopProxy<AppEvent>,
) {
    let Ok(q_json) = serde_json::to_string(query) else {
        return;
    };
    let backwards = if forward { "false" } else { "true" };
    let script = format!(
        r#"(function(){{
            var q = {q_json};
            if (!q) {{ try {{ window.getSelection().removeAllRanges(); }} catch(_){{}} return; }}
            try {{ window.find(q, false, {backwards}, true, false, false, false); }} catch(_){{}}
        }})();"#
    );
    let _ = webview.evaluate_script(&script);
}

/// Clears active find selection inside the page.
pub fn clear_find_in_page(webview: &WebView) {
    let _ = webview.evaluate_script(
        "try { window.getSelection().removeAllRanges(); } catch(_) {}",
    );
}
