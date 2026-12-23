use crate::models::YtError;
use reqwest::Client;
use sha2::{Digest, Sha256};
use std::collections::HashMap;
use std::path::Path;
use url::Url;

const WEB_UA: &str = "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/127.0.0.0 Safari/537.36";

const LIB_URL: &str =
    "https://github.com/yt-dlp/ejs/releases/download/0.8.0/yt.solver.lib.min.js";
const LIB_SHA256: &str = "c55987fe697e5b9ee18830163f7af85327e9bb5c3e674b969d38c8d205eaa577";

const CORE_URL: &str =
    "https://github.com/yt-dlp/ejs/releases/download/0.8.0/yt.solver.core.min.js";
const CORE_SHA256: &str = "18da6ce0758b416e7ae645084f4f8801f9f9d59d6c477c05eaa0ff94ebd8cc00";

/// Returns the `n` query parameter value if present on a `googlevideo.com` URL.
pub fn extract_n_param(raw_url: &str) -> Option<String> {
    let parsed = Url::parse(raw_url).ok()?;
    parsed
        .query_pairs()
        .find(|(k, _)| k == "n")
        .map(|(_, v)| v.into_owned())
        .filter(|v| !v.is_empty())
}

/// Replaces only the `n` query parameter so every other signed parameter stays
/// byte-for-byte identical to what YouTube issued.
pub fn replace_n_param(raw_url: &str, solved: &str) -> String {
    let Some((base, rest)) = raw_url.split_once('?') else {
        return raw_url.to_string();
    };
    let (query, frag) = match rest.split_once('#') {
        Some((q, f)) => (q, Some(f)),
        None => (rest, None),
    };
    let encoded: String = url::form_urlencoded::byte_serialize(solved.as_bytes()).collect();
    let mut changed = false;
    let parts: Vec<String> = query
        .split('&')
        .map(|part| {
            if part == "n" || part.starts_with("n=") {
                changed = true;
                format!("n={encoded}")
            } else {
                part.to_string()
            }
        })
        .collect();
    if !changed {
        return raw_url.to_string();
    }
    match frag {
        Some(f) => format!("{base}?{}#{f}", parts.join("&")),
        None => format!("{base}?{}", parts.join("&")),
    }
}

/// Downloads, SHA-256 verifies, and caches the `yt-dlp/ejs` solver modules
/// used by Dab Browser Android's `NChallengeSolver`.
pub async fn fetch_ejs_modules(cache_dir: &Path) -> Result<String, YtError> {
    let _ = tokio::fs::create_dir_all(cache_dir).await;
    let lib = load_verified_module(cache_dir, "yt.solver.lib.min.js", LIB_URL, LIB_SHA256).await?;
    let core =
        load_verified_module(cache_dir, "yt.solver.core.min.js", CORE_URL, CORE_SHA256).await?;
    Ok(format!("{lib}\nObject.assign(globalThis, lib);\n{core}\n"))
}

async fn load_verified_module(
    cache_dir: &Path,
    file_name: &str,
    url: &str,
    expected_sha256: &str,
) -> Result<String, YtError> {
    let path = cache_dir.join(file_name);
    if let Ok(bytes) = tokio::fs::read(&path).await {
        if sha256_hex(&bytes) == expected_sha256 {
            if let Ok(text) = String::from_utf8(bytes) {
                return Ok(text);
            }
        }
    }
    let client = Client::builder()
        .connect_timeout(std::time::Duration::from_secs(15))
        .timeout(std::time::Duration::from_secs(30))
        .build()
        .map_err(|e| YtError::Network(e.to_string()))?;
    let bytes = client
        .get(url)
        .send()
        .await
        .map_err(|e| YtError::Network(e.to_string()))?
        .error_for_status()
        .map_err(|e| YtError::Network(e.to_string()))?
        .bytes()
        .await
        .map_err(|e| YtError::Network(e.to_string()))?;

    let actual = sha256_hex(&bytes);
    if actual != expected_sha256 {
        return Err(YtError::Network(format!(
            "EJS module hash mismatch for {file_name}"
        )));
    }
    let _ = tokio::fs::write(&path, &bytes).await;
    String::from_utf8(bytes.to_vec()).map_err(|e| YtError::Network(e.to_string()))
}

/// Fetches the watch page HTML and extracts YouTube's `base.js` player script URL.
pub async fn fetch_player_url(video_id: &str) -> Result<String, YtError> {
    let client = Client::builder()
        .user_agent(WEB_UA)
        .connect_timeout(std::time::Duration::from_secs(15))
        .timeout(std::time::Duration::from_secs(20))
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

    extract_player_url(&html)
        .ok_or_else(|| YtError::Network("YouTube player JS URL not found".to_string()))
}

fn extract_player_url(html: &str) -> Option<String> {
    for marker in ["\"jsUrl\":\"", "\"PLAYER_JS_URL\":\"", "src=\"/s/player/"] {
        if let Some(pos) = html.find(marker) {
            let start = if marker.starts_with("src=") {
                pos + 5
            } else {
                pos + marker.len()
            };
            let rest = &html[start..];
            if let Some(end) = rest.find('"') {
                let mut url = rest[..end].replace("\\/", "/");
                if url.starts_with("//") {
                    url = format!("https:{url}");
                } else if url.starts_with('/') {
                    url = format!("https://www.youtube.com{url}");
                }
                if url.contains("base.js") {
                    return Some(url);
                }
            }
        }
    }
    None
}

pub async fn fetch_player_script(player_url: &str) -> Result<String, YtError> {
    let client = Client::builder()
        .user_agent(WEB_UA)
        .connect_timeout(std::time::Duration::from_secs(15))
        .timeout(std::time::Duration::from_secs(30))
        .build()
        .map_err(|e| YtError::Network(e.to_string()))?;
    let script = client
        .get(player_url)
        .header("Cookie", "SOCS=CAE=")
        .send()
        .await
        .map_err(|e| YtError::Network(e.to_string()))?
        .error_for_status()
        .map_err(|e| YtError::Network(e.to_string()))?
        .text()
        .await
        .map_err(|e| YtError::Network(e.to_string()))?;
    if script.is_empty() {
        return Err(YtError::Network("empty YouTube player script".to_string()));
    }
    Ok(script)
}

/// Builds the JS expression executed inside the hidden solver WebView2.
pub fn build_solver_call(player_script: &str, challenges: &[String]) -> String {
    let input = serde_json::json!({
        "type": "player",
        "player": player_script,
        "requests": [
            { "type": "n", "challenges": challenges }
        ],
        "output_preprocessed": true
    });
    format!("JSON.stringify(jsc({input}))")
}

/// Parses the JSON string returned by `jsc(...)` into a map of `challenge -> solved`.
pub fn parse_solver_response(raw: &str) -> Result<HashMap<String, String>, YtError> {
    let value: serde_json::Value =
        serde_json::from_str(raw).map_err(|e| YtError::Network(format!("solver JSON: {e}")))?;
    if value.get("type").and_then(|v| v.as_str()) != Some("result") {
        let msg = value
            .get("message")
            .or_else(|| value.get("type"))
            .and_then(|v| v.as_str())
            .unwrap_or("unknown solver error");
        return Err(YtError::Network(format!("n-solver error: {msg}")));
    }
    let mut out = HashMap::new();
    if let Some(responses) = value.get("responses").and_then(|v| v.as_array()) {
        for resp in responses {
            if resp.get("type").and_then(|v| v.as_str()) != Some("result") {
                continue;
            }
            if let Some(data) = resp.get("data").and_then(|v| v.as_object()) {
                for (k, v) in data {
                    if let Some(s) = v.as_str().filter(|s| !s.is_empty()) {
                        out.insert(k.clone(), s.to_string());
                    }
                }
            }
        }
    }
    Ok(out)
}

fn sha256_hex(bytes: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(bytes);
    format!("{:x}", hasher.finalize())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extracts_and_replaces_only_n_param() {
        let url = "https://rr1.googlevideo.com/videoplayback?itag=18&n=abc123&sig=keepme";
        assert_eq!(extract_n_param(url).as_deref(), Some("abc123"));
        assert_eq!(
            replace_n_param(url, "xyz+99"),
            "https://rr1.googlevideo.com/videoplayback?itag=18&n=xyz%2B99&sig=keepme"
        );
    }

    #[test]
    fn parses_valid_ejs_response() {
        let raw = r#"{"type":"result","responses":[{"type":"result","data":{"old":"new"}}]}"#;
        let map = parse_solver_response(raw).unwrap();
        assert_eq!(map.get("old").map(String::as_str), Some("new"));
    }
}
