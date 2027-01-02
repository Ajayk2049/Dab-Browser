use crate::state::AppEvent;
use dab_adblock::AdBlockEngine;
use tao::event_loop::EventLoopProxy;

#[cfg(target_os = "windows")]
mod win {
    use super::*;
    use std::cell::RefCell;
    use std::collections::HashMap;
    use std::sync::atomic::{AtomicU64, Ordering};
    use std::sync::{mpsc, OnceLock};
    use std::time::{SystemTime, UNIX_EPOCH};
    use webview2_com::Microsoft::Web::WebView2::Win32::*;
    use webview2_com::{take_pwstr, WebResourceRequestedEventHandler};
    use windows_core::{Interface, HSTRING, PWSTR};
    use wry::WebViewExtWindows;

    struct PendingRequest {
        args: ICoreWebView2WebResourceRequestedEventArgs,
        deferral: ICoreWebView2Deferral,
        env: ICoreWebView2Environment,
    }

    struct CheckJob {
        id: u64,
        tab_id: String,
        uri: String,
        source: String,
        request_type: &'static str,
    }

    thread_local! {
        static PENDING: RefCell<HashMap<u64, PendingRequest>> = RefCell::new(HashMap::new());
    }

    static NEXT_ID: AtomicU64 = AtomicU64::new(1);
    static LAST_NOTIFY: AtomicU64 = AtomicU64::new(0);
    static WORKER_TX: OnceLock<mpsc::Sender<CheckJob>> = OnceLock::new();

    fn worker_tx(adblock: AdBlockEngine, proxy: EventLoopProxy<AppEvent>) -> mpsc::Sender<CheckJob> {
        WORKER_TX
            .get_or_init(|| {
                let (tx, rx) = mpsc::channel::<CheckJob>();
                std::thread::Builder::new()
                    .name("dab-adblock".into())
                    .spawn(move || {
                        while let Ok(job) = rx.recv() {
                            let blocked =
                                adblock.should_block(&job.uri, &job.source, job.request_type);
                            let host = if blocked {
                                url::Url::parse(&job.uri)
                                    .ok()
                                    .and_then(|u| u.host_str().map(str::to_string))
                                    .unwrap_or_default()
                            } else {
                                String::new()
                            };
                            let _ = proxy.send_event(AppEvent::AdblockDecision {
                                id: job.id,
                                tab_id: job.tab_id,
                                host,
                                blocked,
                            });
                        }
                    })
                    .expect("spawn dab-adblock worker");
                tx
            })
            .clone()
    }

    /// Completes a deferred WebView2 request decision back on the UI STA thread.
    pub fn apply_decision(id: u64, blocked: bool, proxy: &EventLoopProxy<AppEvent>) {
        let Some(pending) = PENDING.with(|m| m.borrow_mut().remove(&id)) else {
            return;
        };
        unsafe {
            if blocked {
                let ct = HSTRING::from("Content-Type: text/plain");
                let reason = HSTRING::from("Blocked by Dab AdBlock");
                if let Ok(resp) = pending.env.CreateWebResourceResponse(None, 403, &reason, &ct) {
                    let _ = pending.args.SetResponse(&resp);
                }
                let now = SystemTime::now()
                    .duration_since(UNIX_EPOCH)
                    .map(|d| d.as_millis() as u64)
                    .unwrap_or(0);
                let prev = LAST_NOTIFY.load(Ordering::Relaxed);
                if now.saturating_sub(prev) >= 1200 {
                    LAST_NOTIFY.store(now, Ordering::Relaxed);
                    let _ = proxy.send_event(AppEvent::AdblockCountUpdated);
                }
            }
            let _ = pending.deferral.Complete();
        }
    }

    /// Installs a Brave-style off-UI-thread WebView2 `WebResourceRequested` hook
    /// covering ALL resource contexts (restoring ping, event-source, media ads,
    /// and iframe subdocuments) while immediately skipping `FONT` and YouTube
    /// `googlevideo.com/videoplayback` segments before deferral.
    pub fn install(
        webview: &wry::WebView,
        tab_id: String,
        adblock: AdBlockEngine,
        proxy: EventLoopProxy<AppEvent>,
    ) {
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

        let tx = worker_tx(adblock.clone(), proxy);
        let referer_hdr = HSTRING::from("Referer");
        let source_view = core.clone();
        let handler = WebResourceRequestedEventHandler::create(Box::new(move |_sender, args| unsafe {
            let Some(args) = args else {
                return Ok(());
            };
            if !adblock.is_enabled() {
                return Ok(());
            }
            let request = args.Request()?;
            let mut uri_ptr = PWSTR::null();
            request.Uri(&mut uri_ptr)?;
            let uri = take_pwstr(uri_ptr);
            if !(uri.starts_with("http://") || uri.starts_with("https://"))
                || uri.contains("googlevideo.com/videoplayback")
            {
                return Ok(());
            }

            let mut context = COREWEBVIEW2_WEB_RESOURCE_CONTEXT::default();
            args.ResourceContext(&mut context)?;
            if context == COREWEBVIEW2_WEB_RESOURCE_CONTEXT_FONT {
                return Ok(());
            }

            let mut source = String::new();
            if let Ok(headers) = request.Headers() {
                let mut ref_ptr = PWSTR::null();
                if headers.GetHeader(&referer_hdr, &mut ref_ptr).is_ok() && !ref_ptr.0.is_null() {
                    source = take_pwstr(ref_ptr);
                }
            }
            if source.is_empty() {
                let mut src_ptr = PWSTR::null();
                if source_view.Source(&mut src_ptr).is_ok() && !src_ptr.0.is_null() {
                    source = take_pwstr(src_ptr);
                }
            }
            if !(source.starts_with("http://") || source.starts_with("https://")) {
                source = uri.clone();
            }
            let request_type = map_context(context, &uri, &source);

            let Ok(deferral) = args.GetDeferral() else {
                return Ok(());
            };
            let id = NEXT_ID.fetch_add(1, Ordering::Relaxed);
            PENDING.with(|m| {
                m.borrow_mut().insert(
                    id,
                    PendingRequest {
                        args: args.clone(),
                        deferral,
                        env: env.clone(),
                    },
                );
            });
            if tx
                .send(CheckJob {
                    id,
                    tab_id: tab_id.clone(),
                    uri,
                    source,
                    request_type,
                })
                .is_err()
            {
                if let Some(p) = PENDING.with(|m| m.borrow_mut().remove(&id)) {
                    let _ = p.deferral.Complete();
                }
            }
            Ok(())
        }));

        let mut token = 0i64;
        unsafe {
            let _ = core.add_WebResourceRequested(&handler, &mut token);
        }
    }

    fn map_context(
        context: COREWEBVIEW2_WEB_RESOURCE_CONTEXT,
        uri: &str,
        source: &str,
    ) -> &'static str {
        if context == COREWEBVIEW2_WEB_RESOURCE_CONTEXT_SCRIPT {
            "script"
        } else if context == COREWEBVIEW2_WEB_RESOURCE_CONTEXT_STYLESHEET {
            "stylesheet"
        } else if context == COREWEBVIEW2_WEB_RESOURCE_CONTEXT_IMAGE {
            "image"
        } else if context == COREWEBVIEW2_WEB_RESOURCE_CONTEXT_MEDIA {
            "media"
        } else if context == COREWEBVIEW2_WEB_RESOURCE_CONTEXT_XML_HTTP_REQUEST
            || context == COREWEBVIEW2_WEB_RESOURCE_CONTEXT_FETCH
        {
            "xhr"
        } else if context == COREWEBVIEW2_WEB_RESOURCE_CONTEXT_DOCUMENT {
            if uri != source {
                "subdocument"
            } else {
                "document"
            }
        } else if context == COREWEBVIEW2_WEB_RESOURCE_CONTEXT_WEBSOCKET {
            "websocket"
        } else {
            "other"
        }
    }
}

#[cfg(target_os = "windows")]
pub use win::{apply_decision, install};

#[cfg(not(target_os = "windows"))]
pub fn install(
    _webview: &wry::WebView,
    _tab_id: String,
    _adblock: AdBlockEngine,
    _proxy: EventLoopProxy<AppEvent>,
) {}

#[cfg(not(target_os = "windows"))]
pub fn apply_decision(_id: u64, _blocked: bool, _proxy: &EventLoopProxy<AppEvent>) {}
