use crate::state::AppEvent;
use dab_adblock::AdBlockEngine;
use dab_core::DabStore;
use std::time::Duration;
use tao::event_loop::EventLoopProxy;

const LIST_URLS: [&str; 2] = [
    "https://easylist.to/easylist/easylist.txt",
    "https://easylist.to/easylist/easyprivacy.txt",
];

/// Downloads EasyList + EasyPrivacy once per day, caches them under the local
/// Dab Browser data directory, and hot-swaps the live filter engine without
/// blocking the UI thread. Falls back to the cached list when offline.
pub async fn refresh_in_background(adblock: AdBlockEngine, proxy: EventLoopProxy<AppEvent>) {
    tokio::time::sleep(Duration::from_millis(1800)).await;
    let dir = DabStore::default_data_dir();
    let cache = dir.join("adblock_lists.txt");

    let fresh = tokio::fs::metadata(&cache)
        .await
        .ok()
        .and_then(|meta| meta.modified().ok())
        .and_then(|modified| modified.elapsed().ok())
        .is_some_and(|age| age.as_secs() < 24 * 60 * 60);

    let text = if fresh {
        tokio::fs::read_to_string(&cache).await.ok()
    } else {
        match fetch_lists().await {
            Ok(fetched) if fetched.len() > 4096 => {
                let _ = tokio::fs::create_dir_all(&dir).await;
                let _ = tokio::fs::write(&cache, &fetched).await;
                Some(fetched)
            }
            _ => tokio::fs::read_to_string(&cache).await.ok(),
        }
    };

    if let Some(list_text) = text {
        if list_text.len() > 1024 {
            let engine = adblock.clone();
            if tokio::task::spawn_blocking(move || engine.load_list(&list_text))
                .await
                .is_ok()
            {
                let _ = proxy.send_event(AppEvent::StateDirty);
            }
        }
    }
}

async fn fetch_lists() -> Result<String, reqwest::Error> {
    let client = reqwest::Client::builder()
        .user_agent("Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36 DabBrowser/0.4")
        .connect_timeout(Duration::from_secs(12))
        .timeout(Duration::from_secs(40))
        .build()?;
    let mut combined = String::new();
    for url in LIST_URLS {
        let response = client.get(url).send().await?.error_for_status()?;
        combined.push_str(&response.text().await?);
        combined.push('\n');
    }
    Ok(combined)
}
