use crate::state::AppEvent;
use dab_core::DabStore;
use dab_yt::n_challenge;
use std::collections::HashMap;
use tao::dpi::{LogicalPosition, LogicalSize};
use tao::event_loop::EventLoopProxy;
use tao::window::Window;
use wry::{Rect, WebView, WebViewBuilder};

/// A YouTube download waiting for its `n`-challenge parameter to be solved.
pub struct PendingYtDownload {
    pub url: String,
    pub challenge: String,
    pub video_id: String,
    pub connections: u8,
    pub file_name: Option<String>,
}

/// Manages a lazy, hidden offscreen WebView2 that executes `yt-dlp/ejs`
/// `n`-challenge scripts (matching Dab Browser Android's `NChallengeSolver`).
pub struct NSolverHost {
    webview: Option<WebView>,
    ready: bool,
    pending: HashMap<String, PendingYtDownload>,
    queued_scripts: Vec<(String, String)>,
    cache: HashMap<String, String>,
}

impl NSolverHost {
    pub fn new() -> Self {
        Self {
            webview: None,
            ready: false,
            pending: HashMap::new(),
            queued_scripts: Vec::new(),
            cache: HashMap::new(),
        }
    }

    pub fn cached_solution(&self, video_id: &str, challenge: &str) -> Option<&str> {
        self.cache
            .get(&format!("{video_id}|{challenge}"))
            .map(String::as_str)
    }

    pub fn cache_solution(&mut self, video_id: &str, challenge: &str, solved: String) {
        self.cache.insert(format!("{video_id}|{challenge}"), solved);
    }

    pub fn store_pending(&mut self, id: String, item: PendingYtDownload) {
        self.pending.insert(id, item);
    }

    pub fn take_pending(&mut self, id: &str) -> Option<PendingYtDownload> {
        self.pending.remove(id)
    }

    /// Lazily prepares the hidden solver WebView2 and queues the script for execution.
    pub fn submit(
        &mut self,
        window: &Window,
        proxy: &EventLoopProxy<AppEvent>,
        id: String,
        modules: &str,
        call: String,
    ) {
        if self.webview.is_none() {
            let html = format!(
                r#"<!doctype html><html><head><meta charset="utf-8"></head><body><script>
{modules}
window.__dabRunN = function(id, expr) {{
  try {{
    const out = eval(expr);
    window.ipc.postMessage(JSON.stringify({{ id, raw: String(out || '') }}));
  }} catch (e) {{
    window.ipc.postMessage(JSON.stringify({{ id, raw: JSON.stringify({{ type: 'error', message: String(e) }}) }}));
  }}
}};
window.ipc.postMessage(JSON.stringify({{ ready: true }}));
</script></body></html>"#
            );
            let ipc_proxy = proxy.clone();
            let wv = WebViewBuilder::new()
                .with_html(html)
                .with_bounds(Rect {
                    position: LogicalPosition::new(0.0, 0.0).into(),
                    size: LogicalSize::new(1.0, 1.0).into(),
                })
                .with_visible(false)
                .with_ipc_handler(move |req| {
                    let body = req.body();
                    if let Ok(v) = serde_json::from_str::<serde_json::Value>(body) {
                        if v.get("ready").and_then(|b| b.as_bool()) == Some(true) {
                            let _ = ipc_proxy.send_event(AppEvent::NSolverReady);
                            return;
                        }
                        if let (Some(id), Some(raw)) = (
                            v.get("id").and_then(|x| x.as_str()),
                            v.get("raw").and_then(|x| x.as_str()),
                        ) {
                            let _ = ipc_proxy.send_event(AppEvent::NSolved {
                                id: id.to_string(),
                                raw: raw.to_string(),
                            });
                        }
                    }
                })
                .build_as_child(window);
            if let Ok(wv) = wv {
                self.webview = Some(wv);
                self.ready = false;
            }
        }

        if self.ready {
            self.eval_job(&id, &call);
        } else {
            self.queued_scripts.push((id, call));
        }
    }

    pub fn mark_ready_and_flush(&mut self) {
        self.ready = true;
        let jobs = std::mem::take(&mut self.queued_scripts);
        for (id, call) in jobs {
            self.eval_job(&id, &call);
        }
    }

    fn eval_job(&self, id: &str, call: &str) {
        if let Some(wv) = &self.webview {
            let id_json = serde_json::to_string(id).unwrap_or_else(|_| "\"\"".into());
            let call_json = serde_json::to_string(call).unwrap_or_else(|_| "\"\"".into());
            let _ = wv.evaluate_script(&format!("window.__dabRunN({id_json}, {call_json});"));
        }
    }
}

/// Downloads EJS modules (cached on disk), player URL, and player JS on a
/// background Tokio task, then posts `AppEvent::NJobPrepared` back to the UI thread.
pub fn spawn_prepare_job(
    id: String,
    video_id: String,
    challenge: String,
    proxy: EventLoopProxy<AppEvent>,
) {
    tokio::spawn(async move {
        let cache_dir = DabStore::default_data_dir().join("ejs_cache");
        let result = async {
            let modules = n_challenge::fetch_ejs_modules(&cache_dir).await?;
            let player_url = n_challenge::fetch_player_url(&video_id).await?;
            let player_script = n_challenge::fetch_player_script(&player_url).await?;
            let call = n_challenge::build_solver_call(&player_script, &[challenge]);
            Ok::<(String, String), dab_yt::YtError>((modules, call))
        }
        .await;

        match result {
            Ok((modules, call)) => {
                let _ = proxy.send_event(AppEvent::NJobPrepared { id, modules, call });
            }
            Err(e) => {
                let _ = proxy.send_event(AppEvent::NSolved {
                    id,
                    raw: serde_json::json!({ "type": "error", "message": e.to_string() })
                        .to_string(),
                });
            }
        }
    });
}
