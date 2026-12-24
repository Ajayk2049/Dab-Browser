use crate::state::AppEvent;
use dab_yt::pot_jnn;
use std::collections::HashMap;
use std::time::{Duration, Instant};
use tao::dpi::{LogicalPosition, LogicalSize};
use tao::event_loop::EventLoopProxy;
use tao::window::Window;
use wry::{Rect, WebView, WebViewBuilder};

const BOTGUARD_HTML: &str = r#"<!DOCTYPE html><html lang=en><head><title></title><script>
function ipcPost(obj){try{window.ipc.postMessage(JSON.stringify(obj));}catch(_){}}
function loadBotGuard(a){this.vm=this[a.globalName];this.program=a.program;this.vmFunctions={};if(!this.vm||!this.vm.a){throw new Error("BotGuard VM missing");}const b=function(c,e,f,d){this.vmFunctions={asyncSnapshotFunction:c,shutdownFunction:e,passEventFunction:f,checkCameraFunction:d}};this.vm.a(this.program,b,true,this.userInteractionElement,function(){},[[],[]]);return new Promise(function(d,c){var i=0;var id=setInterval(function(){if(this.vmFunctions.asyncSnapshotFunction){clearInterval(id);d(this);}else if(++i>=10000){clearInterval(id);c("asyncSnapshot timeout");}},1);})}
function snapshot(a){return new Promise(function(c,b){if(!this.vmFunctions.asyncSnapshotFunction)return b(new Error("asyncSnapshot missing"));this.vmFunctions.asyncSnapshotFunction(function(d){c(d)},[a.contentBinding,a.signedTimestamp,a.webPoSignalOutput,a.skipPrivacyBuffer])})}
function runBotGuard(c){const b=c.interpreterJavascript.privateDoNotAccessOrElseSafeScriptWrappedValue;if(!b)throw new Error("Could not load VM");new Function(b)();const a=[];return loadBotGuard({globalName:c.globalName,globalObj:this,program:c.program}).then(function(d){return d.snapshot({webPoSignalOutput:a})}).then(function(d){return{webPoSignalOutput:a,botguardResponse:d}})}
function obtainPoToken(c,f,d){const b=c[0];if(!b)throw new Error("PMD:Undefined");const e=b(f);if(!(e instanceof Function))throw new Error("APF:Failed");const a=e(d);if(!a||!(a instanceof Uint8Array))throw new Error("ODM:Invalid");return a}
window.__dabRunBg=function(data){try{runBotGuard(data).then(function(r){this.webPoSignalOutput=r.webPoSignalOutput;ipcPost({kind:"bg_result",response:r.botguardResponse})},function(e){ipcPost({kind:"error",message:String(e)})})}catch(e){ipcPost({kind:"error",message:String(e)})}};
window.__dabSetIt=function(arr){this.integrityToken=new Uint8Array(arr);ipcPost({kind:"ready"})};
window.__dabMintPot=function(id,bytes){try{const p=obtainPoToken(webPoSignalOutput,integrityToken,new Uint8Array(bytes));ipcPost({kind:"pot",id:id,bytes:Array.from(p)})}catch(e){ipcPost({kind:"pot_err",id:id,message:String(e)})}};
ipcPost({kind:"init"});
</script></head><body></body></html>"#;

/// A YouTube operation waiting for a minted BotGuard `poToken`.
pub enum PendingPotJob {
    Fetch {
        url: String,
        visitor_data: String,
    },
    Single {
        url: String,
        connections: u8,
        file_name: Option<String>,
    },
    Muxed {
        video_url: String,
        audio_url: String,
        file_name: String,
    },
}

/// Port of Dab Browser Android's `PoTokenProvider.kt`: runs YouTube's JNN
/// BotGuard challenge in a hidden offscreen WebView2 and caches minted tokens.
pub struct PoTokenHost {
    webview: Option<WebView>,
    ready: bool,
    booting: bool,
    expires_at: Option<Instant>,
    cache: HashMap<String, String>,
    pending: HashMap<String, Vec<PendingPotJob>>,
    queued_ids: Vec<String>,
}

impl PoTokenHost {
    pub fn new() -> Self {
        Self {
            webview: None,
            ready: false,
            booting: false,
            expires_at: None,
            cache: HashMap::new(),
            pending: HashMap::new(),
            queued_ids: Vec::new(),
        }
    }

    pub fn cached(&self, video_id: &str) -> Option<&str> {
        self.cache.get(video_id).map(String::as_str)
    }

    pub fn is_session_valid(&self) -> bool {
        self.ready && self.expires_at.is_some_and(|exp| Instant::now() < exp)
    }

    /// Queues a job to run once a `pot` token is minted for `video_id`.
    pub fn request_mint(
        &mut self,
        window: &Window,
        proxy: &EventLoopProxy<AppEvent>,
        video_id: String,
        job: PendingPotJob,
    ) {
        self.pending
            .entry(video_id.clone())
            .or_default()
            .push(job);
        if self.is_session_valid() {
            self.eval_mint(&video_id);
            return;
        }
        if !self.queued_ids.contains(&video_id) {
            self.queued_ids.push(video_id);
        }
        if !self.booting {
            self.boot_session(window, proxy);
        }
    }

    fn boot_session(&mut self, window: &Window, proxy: &EventLoopProxy<AppEvent>) {
        self.ready = false;
        self.booting = true;
        self.webview = None;
        let ipc_proxy = proxy.clone();
        let built = WebViewBuilder::new()
            .with_html(BOTGUARD_HTML)
            .with_user_agent(pot_jnn::CHROME_UA)
            .with_bounds(Rect {
                position: LogicalPosition::new(0.0, 0.0).into(),
                size: LogicalSize::new(1.0, 1.0).into(),
            })
            .with_visible(false)
            .with_ipc_handler(move |req| {
                let Ok(v) = serde_json::from_str::<serde_json::Value>(req.body()) else {
                    return;
                };
                match v.get("kind").and_then(|k| k.as_str()).unwrap_or("") {
                    "init" => spawn_fetch_create(ipc_proxy.clone()),
                    "bg_result" => {
                        if let Some(resp) = v.get("response").and_then(|x| x.as_str()) {
                            spawn_fetch_it(resp.to_string(), ipc_proxy.clone());
                        }
                    }
                    "ready" => {
                        let _ = ipc_proxy.send_event(AppEvent::PotSessionReady);
                    }
                    "pot" => {
                        let Some(id) = v.get("id").and_then(|x| x.as_str()) else { return };
                        let bytes: Vec<u8> = v
                            .get("bytes")
                            .and_then(|x| x.as_array())
                            .map(|arr| arr.iter().filter_map(|n| n.as_u64().map(|b| b as u8)).collect())
                            .unwrap_or_default();
                        let pot = (!bytes.is_empty()).then(|| pot_jnn::encode_pot_bytes(&bytes));
                        let _ = ipc_proxy.send_event(AppEvent::PotMinted {
                            video_id: id.to_string(),
                            pot,
                        });
                    }
                    "pot_err" => {
                        let id = v.get("id").and_then(|x| x.as_str()).unwrap_or("").to_string();
                        let _ = ipc_proxy.send_event(AppEvent::PotMinted { video_id: id, pot: None });
                    }
                    "error" => {
                        let _ = ipc_proxy.send_event(AppEvent::PotFailed);
                    }
                    _ => {}
                }
            })
            .build_as_child(window);
        if let Ok(wv) = built {
            self.webview = Some(wv);
        } else {
            self.fail_all();
        }
    }

    pub fn on_create_ready(&self, data_json: &str) {
        if let Some(wv) = &self.webview {
            let _ = wv.evaluate_script(&format!("window.__dabRunBg({data_json});"));
        }
    }

    pub fn on_integrity_ready(&mut self, token_bytes: &[u8], ttl_secs: u64) {
        let safe_ttl = ttl_secs.saturating_sub(600).max(60);
        self.expires_at = Some(Instant::now() + Duration::from_secs(safe_ttl));
        if let Some(wv) = &self.webview {
            let arr_json = serde_json::to_string(token_bytes).unwrap_or_else(|_| "[]".into());
            let _ = wv.evaluate_script(&format!("window.__dabSetIt({arr_json});"));
        }
    }

    pub fn on_session_ready(&mut self) {
        self.booting = false;
        self.ready = true;
        let ids = std::mem::take(&mut self.queued_ids);
        for id in ids {
            self.eval_mint(&id);
        }
    }

    pub fn take_minted(&mut self, video_id: &str, pot: Option<String>) -> Vec<PendingPotJob> {
        if let Some(ref p) = pot {
            self.cache.insert(video_id.to_string(), p.clone());
        }
        self.pending.remove(video_id).unwrap_or_default()
    }

    pub fn fail_all(&mut self) -> Vec<PendingPotJob> {
        self.booting = false;
        self.ready = false;
        self.webview = None;
        self.queued_ids.clear();
        self.pending.drain().flat_map(|(_, jobs)| jobs).collect()
    }

    fn eval_mint(&self, video_id: &str) {
        if let Some(wv) = &self.webview {
            let id_json = serde_json::to_string(video_id).unwrap_or_else(|_| "\"\"".into());
            let bytes_json = serde_json::to_string(video_id.as_bytes()).unwrap_or_else(|_| "[]".into());
            let _ = wv.evaluate_script(&format!("window.__dabMintPot({id_json}, {bytes_json});"));
        }
    }
}

fn spawn_fetch_create(proxy: EventLoopProxy<AppEvent>) {
    tokio::spawn(async move {
        match pot_jnn::fetch_create_payload().await {
            Ok(data_json) => { let _ = proxy.send_event(AppEvent::PotCreateReady { data_json }); }
            Err(e) => {
                eprintln!("[dab-pot] JNN Create failed: {e}");
                let _ = proxy.send_event(AppEvent::PotFailed);
            }
        }
    });
}

fn spawn_fetch_it(response: String, proxy: EventLoopProxy<AppEvent>) {
    tokio::spawn(async move {
        match pot_jnn::fetch_integrity_token(&response).await {
            Ok((token_bytes, ttl_secs)) => {
                let _ = proxy.send_event(AppEvent::PotIntegrityReady { token_bytes, ttl_secs });
            }
            Err(e) => {
                eprintln!("[dab-pot] JNN GenerateIT failed: {e}");
                let _ = proxy.send_event(AppEvent::PotFailed);
            }
        }
    });
}
