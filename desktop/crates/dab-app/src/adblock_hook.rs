use crate::state::AppEvent;
use dab_adblock::AdBlockEngine;
use tao::event_loop::EventLoopProxy;

/// Installs a WebView2 `WebResourceRequested` hook so EasyList/uBlock network
/// rules block real sub-resource requests (scripts, XHR, images, frames), not
/// just top-level navigations. Blocked requests receive an empty HTTP 403.
#[cfg(target_os = "windows")]
pub fn install(webview: &wry::WebView, adblock: AdBlockEngine, proxy: EventLoopProxy<AppEvent>) {
    use std::sync::atomic::{AtomicU64, Ordering};
    use std::sync::Arc;
    use std::time::{SystemTime, UNIX_EPOCH};
    use webview2_com::Microsoft::Web::WebView2::Win32::*;
    use webview2_com::{take_pwstr, WebResourceRequestedEventHandler};
    use windows_core::{Interface, HSTRING, PWSTR};
    use wry::WebViewExtWindows;

    let controller = webview.controller();
    let Ok(core) = (unsafe { controller.CoreWebView2() }) else {
        return;
    };
    let Ok(core2) = core.cast::<ICoreWebView2_2>() else {
        return;
    };
    let Ok(env) = (unsafe { core2.Environment() }) else {
        return;
    };

    let filter = HSTRING::from("*");
    if unsafe { core.AddWebResourceRequestedFilter(&filter, COREWEBVIEW2_WEB_RESOURCE_CONTEXT_ALL) }
        .is_err()
    {
        return;
    }

    let last_notify = Arc::new(AtomicU64::new(0));
    let source_view = core.clone();
    let handler = WebResourceRequestedEventHandler::create(Box::new(move |_sender, args| unsafe {
        let Some(args) = args else {
            return Ok(());
        };
        let request = args.Request()?;
        let mut uri_ptr = PWSTR::null();
        request.Uri(&mut uri_ptr)?;
        let uri = take_pwstr(uri_ptr);
        if !(uri.starts_with("http://") || uri.starts_with("https://")) {
            return Ok(());
        }

        let mut context = COREWEBVIEW2_WEB_RESOURCE_CONTEXT::default();
        args.ResourceContext(&mut context)?;
        let request_type = map_context(context);

        let mut source = String::new();
        if let Ok(headers) = request.Headers() {
            let mut ref_ptr = PWSTR::null();
            let name = HSTRING::from("Referer");
            if headers.GetHeader(&name, &mut ref_ptr).is_ok() && !ref_ptr.0.is_null() {
                source = take_pwstr(ref_ptr);
            }
        }
        if source.is_empty() {
            let mut src_ptr = PWSTR::null();
            if source_view.Source(&mut src_ptr).is_ok() && !src_ptr.0.is_null() {
                source = take_pwstr(src_ptr);
            }
        }
        // `adblock::request::Request::new` rejects empty or non-HTTP source URLs
        // (such as `about:blank` during initial page load), which lets early ads
        // slip through. Fall back to the request URI itself in that case.
        if !(source.starts_with("http://") || source.starts_with("https://")) {
            source = uri.clone();
        }

        if adblock.should_block(&uri, &source, request_type) {
            let content_type = HSTRING::from("Content-Type: text/plain");
            let reason = HSTRING::from("Blocked by Dab AdBlock");
            if let Ok(response) = env.CreateWebResourceResponse(None, 403, &reason, &content_type) {
                let _ = args.SetResponse(&response);
                let now = SystemTime::now()
                    .duration_since(UNIX_EPOCH)
                    .map(|d| d.as_millis() as u64)
                    .unwrap_or(0);
                let previous = last_notify.load(Ordering::Relaxed);
                if now.saturating_sub(previous) >= 200 {
                    last_notify.store(now, Ordering::Relaxed);
                    let _ = proxy.send_event(AppEvent::StateDirty);
                }
            }
        }
        Ok(())
    }));

    let mut token = 0i64;
    unsafe {
        let _ = core.add_WebResourceRequested(&handler, &mut token);
    }
}

#[cfg(target_os = "windows")]
fn map_context(
    context: webview2_com::Microsoft::Web::WebView2::Win32::COREWEBVIEW2_WEB_RESOURCE_CONTEXT,
) -> &'static str {
    use webview2_com::Microsoft::Web::WebView2::Win32::*;
    if context == COREWEBVIEW2_WEB_RESOURCE_CONTEXT_SCRIPT {
        "script"
    } else if context == COREWEBVIEW2_WEB_RESOURCE_CONTEXT_STYLESHEET {
        "stylesheet"
    } else if context == COREWEBVIEW2_WEB_RESOURCE_CONTEXT_IMAGE {
        "image"
    } else if context == COREWEBVIEW2_WEB_RESOURCE_CONTEXT_MEDIA
        || context == COREWEBVIEW2_WEB_RESOURCE_CONTEXT_FONT
    {
        if context == COREWEBVIEW2_WEB_RESOURCE_CONTEXT_FONT {
            "font"
        } else {
            "media"
        }
    } else if context == COREWEBVIEW2_WEB_RESOURCE_CONTEXT_XML_HTTP_REQUEST
        || context == COREWEBVIEW2_WEB_RESOURCE_CONTEXT_FETCH
    {
        "xhr"
    } else if context == COREWEBVIEW2_WEB_RESOURCE_CONTEXT_DOCUMENT {
        "document"
    } else if context == COREWEBVIEW2_WEB_RESOURCE_CONTEXT_WEBSOCKET {
        "websocket"
    } else {
        "other"
    }
}

#[cfg(not(target_os = "windows"))]
pub fn install(_webview: &wry::WebView, _adblock: AdBlockEngine, _proxy: EventLoopProxy<AppEvent>) {
}
