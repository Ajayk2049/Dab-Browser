use crate::state::AppEvent;
use std::cell::RefCell;
use std::collections::HashMap;
use tao::event_loop::EventLoopProxy;
use wry::WebView;

/// Normalizes a URL or host into a bare lowercase hostname without `www.`.
pub fn normalize_site_host(input: &str) -> Option<String> {
    let trimmed = input.trim().to_ascii_lowercase();
    if trimmed.is_empty() {
        return None;
    }
    let without_scheme = trimmed
        .strip_prefix("https://")
        .or_else(|| trimmed.strip_prefix("http://"))
        .unwrap_or(&trimmed);
    let host_port = without_scheme.split(['/', '?', '#']).next().unwrap_or("");
    let host = host_port.split(':').next().unwrap_or("");
    let host = host.strip_prefix("www.").unwrap_or(host);
    if host.is_empty() {
        None
    } else {
        Some(host.to_string())
    }
}

#[cfg(target_os = "windows")]
mod win {
    use super::*;
    use webview2_com::Microsoft::Web::WebView2::Win32::*;
    use webview2_com::{take_pwstr, PermissionRequestedEventHandler};
    use windows_core::PWSTR;
    use wry::WebViewExtWindows;

    struct PendingPermission {
        deferral: ICoreWebView2Deferral,
        args: ICoreWebView2PermissionRequestedEventArgs,
    }

    static NEXT_ID: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);

    thread_local! {
        // WebView2 COM objects are strictly UI-thread STA, so store pending
        // deferrals in thread-local storage rather than a global `Send` mutex.
        static PENDING: RefCell<HashMap<u64, PendingPermission>> = RefCell::new(HashMap::new());
    }

    fn kind_label(kind: COREWEBVIEW2_PERMISSION_KIND) -> &'static str {
        if kind == COREWEBVIEW2_PERMISSION_KIND_CAMERA {
            "camera"
        } else if kind == COREWEBVIEW2_PERMISSION_KIND_MICROPHONE {
            "microphone"
        } else if kind == COREWEBVIEW2_PERMISSION_KIND_GEOLOCATION {
            "location"
        } else if kind == COREWEBVIEW2_PERMISSION_KIND_NOTIFICATIONS {
            "notifications"
        } else if kind == COREWEBVIEW2_PERMISSION_KIND_CLIPBOARD_READ {
            "clipboard"
        } else {
            "permission"
        }
    }

    pub fn install_permission_hook(webview: &WebView, proxy: EventLoopProxy<AppEvent>) {
        let controller = webview.controller();
        let Ok(core) = (unsafe { controller.CoreWebView2() }) else {
            return;
        };
        let handler =
            PermissionRequestedEventHandler::create(Box::new(move |_sender, args| {
                let Some(args) = args else {
                    return Ok(());
                };
                let mut kind = COREWEBVIEW2_PERMISSION_KIND_UNKNOWN_PERMISSION;
                let mut uri_ptr = PWSTR::null();
                unsafe {
                    let _ = args.PermissionKind(&mut kind);
                    let _ = args.Uri(&mut uri_ptr);
                }
                let uri = if !uri_ptr.0.is_null() {
                    take_pwstr(uri_ptr)
                } else {
                    String::new()
                };
                let host = normalize_site_host(&uri).unwrap_or_else(|| uri.clone());
                let perm = kind_label(kind).to_string();
                let Ok(deferral) = (unsafe { args.GetDeferral() }) else {
                    return Ok(());
                };
                let id = NEXT_ID.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                PENDING.with(|map| {
                    map.borrow_mut().insert(id, PendingPermission { deferral, args });
                });
                let _ = proxy.send_event(AppEvent::PermissionRequested { id, host, kind: perm });
                Ok(())
            }));
        let mut token = 0i64;
        unsafe {
            let _ = core.add_PermissionRequested(&handler, &mut token);
        }
    }

    pub fn resolve_permission(id: u64, allow: bool) {
        let entry = PENDING.with(|map| map.borrow_mut().remove(&id));
        if let Some(pending) = entry {
            let state = if allow {
                COREWEBVIEW2_PERMISSION_STATE_ALLOW
            } else {
                COREWEBVIEW2_PERMISSION_STATE_DENY
            };
            unsafe {
                let _ = pending.args.SetState(state);
                let _ = pending.deferral.Complete();
            }
        }
    }
}

#[cfg(target_os = "windows")]
pub use win::{install_permission_hook, resolve_permission};

#[cfg(not(target_os = "windows"))]
pub fn install_permission_hook(_webview: &WebView, _proxy: EventLoopProxy<AppEvent>) {}

#[cfg(not(target_os = "windows"))]
pub fn resolve_permission(_id: u64, _allow: bool) {}
