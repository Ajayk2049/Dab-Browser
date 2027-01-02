use reqwest::Client;

use crate::formats::build_video;
use crate::models::{YtError, YtVideo};
use crate::response::PlayerResponse;
use crate::ClientProfile;

pub(crate) async fn probe_stream_ok(url: &str, user_agent: &str, size_bytes: Option<u64>) -> bool {
    let Ok(client) = Client::builder()
        .user_agent(user_agent)
        .connect_timeout(std::time::Duration::from_secs(6))
        .timeout(std::time::Duration::from_secs(8))
        .build()
    else {
        return true;
    };
    let head_ok = match client
        .get(url)
        .header("Accept-Encoding", "identity")
        .header("Cookie", "SOCS=CAE=")
        .header("Range", "bytes=0-65535")
        .send()
        .await
    {
        Ok(resp) => resp.status().as_u16() != 403,
        Err(_) => true,
    };
    if !head_ok {
        return false;
    }
    // Probe at 90% of `clen` to catch any mid-stream PO-token wall (13–24 MiB+).
    if let Some(total) = size_bytes.filter(|&n| n > 10 * 1024 * 1024) {
        let start = (total as f64 * 0.90) as u64;
        let end = (start + 1023).min(total - 1);
        if let Ok(resp) = client
            .get(url)
            .header("Accept-Encoding", "identity")
            .header("Cookie", "SOCS=CAE=")
            .header("Range", format!("bytes={start}-{end}"))
            .send()
            .await
        {
            if resp.status().as_u16() == 403 {
                return false;
            }
        }
    }
    true
}

#[allow(dead_code)]
pub(crate) async fn fetch_visitor_data(video_id: &str) -> Result<String, YtError> {
    let client = Client::builder()
        .user_agent("Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/127.0.0.0 Safari/537.36")
        .connect_timeout(std::time::Duration::from_secs(10))
        .timeout(std::time::Duration::from_secs(15))
        .build()
        .map_err(|e| YtError::Network(e.to_string()))?;
    let html = client
        .get(format!("https://www.youtube.com/watch?v={video_id}"))
        .header("Cookie", "SOCS=CAE=")
        .header("Accept-Language", "en-US,en;q=0.9")
        .send()
        .await
        .map_err(|e| YtError::Network(e.to_string()))?
        .text()
        .await
        .map_err(|e| YtError::Network(e.to_string()))?;

    for marker in ["\"VISITOR_DATA\":\"", "\"visitorData\":\""] {
        if let Some(pos) = html.find(marker) {
            let rest = &html[pos + marker.len()..];
            if let Some(end) = rest.find('"') {
                let value = &rest[..end];
                if !value.is_empty() {
                    return Ok(value.to_string());
                }
            }
        }
    }
    Err(YtError::Network("visitorData not found".to_string()))
}

pub(crate) async fn fetch_with_profile(
    video_id: &str,
    profile: &ClientProfile,
    visitor_data: Option<&str>,
    po_token: Option<&str>,
) -> Result<YtVideo, YtError> {
    let client = Client::builder()
        .user_agent(profile.user_agent)
        .connect_timeout(std::time::Duration::from_secs(15))
        .timeout(std::time::Duration::from_secs(25))
        .build()
        .map_err(|e| YtError::Network(e.to_string()))?;

    let mut client_ctx = serde_json::json!({
        "clientName": profile.name,
        "clientVersion": profile.version,
        "deviceMake": profile.device_make,
        "deviceModel": profile.device_model,
        "osName": profile.os_name,
        "osVersion": profile.os_version,
        "hl": "en",
        "gl": "US",
        "utcOffsetMinutes": 0
    });
    if let Some(sdk) = profile.android_sdk {
        client_ctx["androidSdkVersion"] = serde_json::json!(sdk);
    }
    if let Some(platform) = profile.platform {
        client_ctx["platform"] = serde_json::json!(platform);
    }
    if let Some(vd) = visitor_data {
        client_ctx["visitorData"] = serde_json::json!(vd);
    }

    let mut body = serde_json::json!({
        "context": { "client": client_ctx },
        "videoId": video_id,
        "contentCheckOk": true,
        "racyCheckOk": true,
        "playbackContext": {
            "contentPlaybackContext": { "html5Preference": "HTML5_PREF_WANTS" }
        }
    });
    if let Some(pot) = po_token.filter(|s| !s.is_empty()) {
        body["serviceIntegrityDimensions"] = serde_json::json!({ "poToken": pot });
    }
    let endpoint = format!("https://{}/youtubei/v1/player?prettyPrint=false", profile.host);
    let mut req = client
        .post(&endpoint)
        .header("Content-Type", "application/json")
        .header("Origin", format!("https://{}", profile.host))
        .header("Referer", format!("https://{}/", profile.host))
        .header("Cookie", "SOCS=CAE=")
        .header("X-YouTube-Client-Name", profile.header_id)
        .header("X-YouTube-Client-Version", profile.version);
    if let Some(vd) = visitor_data.filter(|s| !s.is_empty()) {
        req = req.header("X-Goog-Visitor-Id", vd);
    }
    let response = req
        .body(body.to_string())
        .send()
        .await
        .map_err(|e| YtError::Network(e.to_string()))?;
    if !response.status().is_success() {
        return Err(YtError::Network(format!(
            "HTTP {}",
            response.status().as_u16()
        )));
    }
    let raw = response
        .text()
        .await
        .map_err(|e| YtError::Network(e.to_string()))?;
    let parsed: PlayerResponse = serde_json::from_str(&raw)
        .map_err(|e| YtError::Network(format!("invalid response: {e}")))?;
    build_video(video_id.to_string(), parsed)
}
