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
        IsDocumentPlayingAudioChangedEventHandler, IsMutedChangedEventHandler,
        NavigationCompletedEventHandler, NavigationStartingEventHandler,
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
/// without mutating the page DOM (safe for React/YouTube/GitHub).
pub fn find_in_page(webview: &WebView, query: &str, forward: bool) {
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
