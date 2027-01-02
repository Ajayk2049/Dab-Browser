use crate::state::AppEvent;
use dab_adblock::AdBlockEngine;
use dab_core::DabStore;
use std::time::Duration;
use tao::event_loop::EventLoopProxy;

/// Filter lists covering ads, trackers, fake-update/scareware overlays, and
/// popups (EasyList + EasyPrivacy + uBlock Origin base/badware/quick-fixes).
const LIST_URLS: [&str; 5] = [
    "https://easylist.to/easylist/easylist.txt",
    "https://easylist.to/easylist/easyprivacy.txt",
    "https://ublockorigin.github.io/uAssets/filters/filters.min.txt",
    "https://ublockorigin.github.io/uAssets/filters/badware.min.txt",
    "https://ublockorigin.github.io/uAssets/filters/quick-fixes.min.txt",
];

const TEXT_CACHE_NAME: &str = "adblock_lists_v2.txt";
const BIN_CACHE_NAME: &str = "adblock_engine_v2.bin";
const META_CACHE_NAME: &str = "adblock_engine_v2.count";

/// Quickly hydrates the compiled FlatBuffers rule engine on startup so the very
/// first page opened doesn't load unfiltered.
pub fn preload_cached_engine(adblock: &AdBlockEngine) {
    let dir = DabStore::default_data_dir();
    let bin = dir.join(BIN_CACHE_NAME);
    let meta = dir.join(META_CACHE_NAME);
    if let Ok(raw_count) = std::fs::read_to_string(&meta) {
        if let Ok(count) = raw_count.trim().parse::<u64>() {
            if count > 0 && adblock.load_cache(&bin, count) {
                return;
            }
        }
    }
    // Fall back to cached text list immediately if the binary cache isn't built yet.
    let v2 = dir.join(TEXT_CACHE_NAME);
    let legacy = dir.join("adblock_lists.txt");
    let text = std::fs::read_to_string(&v2)
        .or_else(|_| std::fs::read_to_string(&legacy))
        .ok();
    if let Some(list_text) = text {
        if list_text.len() > 1024 {
            let count = adblock.load_list(&list_text) as u64;
            let _ = adblock.save_cache(&bin);
            let _ = std::fs::write(&meta, count.to_string());
        }
    }
}

/// Refreshes EasyList, EasyPrivacy, and uBlock Origin lists once per day in the
/// background, hot-swaps the live engine, and persists the FlatBuffers cache.
pub async fn refresh_in_background(adblock: AdBlockEngine, proxy: EventLoopProxy<AppEvent>) {
    refresh_inner(adblock, proxy, false).await;
}

pub async fn force_refresh(adblock: AdBlockEngine, proxy: EventLoopProxy<AppEvent>) {
    refresh_inner(adblock, proxy, true).await;
}

async fn refresh_inner(adblock: AdBlockEngine, proxy: EventLoopProxy<AppEvent>, force: bool) {
    let dir = DabStore::default_data_dir();
    let cache = dir.join(TEXT_CACHE_NAME);
    let bin = dir.join(BIN_CACHE_NAME);
    let meta = dir.join(META_CACHE_NAME);

    if !force {
        let fresh = tokio::fs::metadata(&cache)
            .await
            .ok()
            .and_then(|m| m.modified().ok())
            .and_then(|modified| modified.elapsed().ok())
            .is_some_and(|age| age.as_secs() < 24 * 60 * 60);

        if fresh {
            return;
        }
    }

    let fetched = fetch_lists().await;
    if fetched.len() > 4096 {
        let _ = tokio::fs::create_dir_all(&dir).await;
        let _ = tokio::fs::write(&cache, &fetched).await;
        let engine = adblock.clone();
        if let Ok(count) = tokio::task::spawn_blocking(move || {
            let count = engine.load_list(&fetched) as u64;
            let _ = engine.save_cache(&bin);
            let _ = std::fs::write(&meta, count.to_string());
            count
        })
        .await
        {
            if count > 0 {
                let _ = proxy.send_event(AppEvent::StateDirty);
            }
        }
    }
}

async fn fetch_lists() -> String {
    let client = match reqwest::Client::builder()
        .user_agent("Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36 DabBrowser/0.4")
        .connect_timeout(Duration::from_secs(12))
        .timeout(Duration::from_secs(35))
        .build()
    {
        Ok(c) => c,
        Err(_) => return String::new(),
    };
    let mut combined = String::new();
    for url in LIST_URLS {
        if let Ok(resp) = client.get(url).send().await {
            if resp.status().is_success() {
                if let Ok(text) = resp.text().await {
                    if text.len() > 1024 {
                        combined.push_str(&text);
                        combined.push('\n');
                    }
                }
            }
        }
    }
    combined
}
