use crate::YtError;
use base64::{engine::general_purpose, Engine as _};
use reqwest::Client;
use serde_json::{json, Value};

const JNN_CREATE_URL: &str = "https://www.youtube.com/api/jnn/v1/Create";
const JNN_GEN_IT_URL: &str = "https://www.youtube.com/api/jnn/v1/GenerateIT";
const JNN_API_KEY: &str = "AIzaSyDyT5W0Jh49F30Pqqtyfdf7pDLFKLJoAnw";
const JNN_SITE_KEY: &str = "O43z0dpjhgX20SCx4KAo";
pub const CHROME_UA: &str = "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36";

/// Fetches YouTube `visitorData` matching Android's `YoutubeDownloader._obtainVisitorData`:
/// tries `POST /youtubei/v1/visitor_id` first, then falls back to watch page HTML.
pub async fn fetch_visitor_data(video_id: &str) -> Result<String, YtError> {
    let client = Client::builder()
        .user_agent(CHROME_UA)
        .connect_timeout(std::time::Duration::from_secs(10))
        .timeout(std::time::Duration::from_secs(15))
        .build()
        .map_err(|e| YtError::Network(e.to_string()))?;

    let body = json!({
        "context": {
            "client": {
                "clientName": "WEB",
                "clientVersion": "2.20260708.05.00",
                "clientScreen": "WATCH"
            }
        }
    })
    .to_string();
    if let Ok(resp) = client
        .post("https://www.youtube.com/youtubei/v1/visitor_id?prettyPrint=false")
        .header("Content-Type", "application/json")
        .header("Referer", "https://www.youtube.com/")
        .header("Cookie", "SOCS=CAE=")
        .header("X-YouTube-Client-Name", "1")
        .header("X-YouTube-Client-Version", "2.20260708.05.00")
        .body(body)
        .send()
        .await
    {
        if let Ok(text) = resp.text().await {
            if let Ok(v) = serde_json::from_str::<Value>(&text) {
                if let Some(vd) = v
                    .pointer("/responseContext/visitorData")
                    .and_then(|x| x.as_str())
                    .filter(|s| !s.is_empty())
                {
                    return Ok(vd.to_string());
                }
            }
        }
    }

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
    Err(YtError::Network("visitorData not found".into()))
}

/// Calls YouTube's JNN `/Create` endpoint and returns the normalized BotGuard JSON payload.
pub async fn fetch_create_payload() -> Result<String, YtError> {
    let body = json!([JNN_SITE_KEY]).to_string();
    let raw = post_jnn(JNN_CREATE_URL, &body).await?;
    parse_create_payload(&raw)
}

/// Exchanges a BotGuard response for `(integrity_token_bytes, ttl_secs)`.
pub async fn fetch_integrity_token(botguard_response: &str) -> Result<(Vec<u8>, u64), YtError> {
    let body = json!([JNN_SITE_KEY, botguard_response]).to_string();
    let raw = post_jnn(JNN_GEN_IT_URL, &body).await?;
    let arr: Vec<Value> =
        serde_json::from_str(&raw).map_err(|e| YtError::Network(format!("JNN IT json: {e}")))?;
    let token_b64 = arr
        .first()
        .and_then(|v| v.as_str())
        .ok_or_else(|| YtError::Network("JNN IT missing token".into()))?;
    let ttl_secs = arr.get(1).and_then(|v| v.as_u64()).unwrap_or(3600);
    let bytes = decode_url_base64(token_b64)?;
    Ok((bytes, ttl_secs))
}

/// Appends URL-encoded `&pot=<token>` using raw string concatenation so signed
/// `sparams` remain untouched (mirrors Android `Uri.encodeQueryComponent`).
pub fn append_pot_param(url: &str, pot_token: &str) -> String {
    if pot_token.is_empty() || url.contains("pot=") {
        return url.to_string();
    }
    let encoded: String = pot_token
        .bytes()
        .flat_map(|b| match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                vec![b as char]
            }
            _ => format!("%{b:02X}").chars().collect(),
        })
        .collect();
    let sep = if url.contains('?') { '&' } else { '?' };
    format!("{url}{sep}pot={encoded}")
}

/// Encodes raw PoToken bytes as URL-safe Base64 (matching Android `PoTokenProvider.kt`).
pub fn encode_pot_bytes(bytes: &[u8]) -> String {
    general_purpose::STANDARD
        .encode(bytes)
        .replace('+', "-")
        .replace('/', "_")
}

async fn post_jnn(url: &str, body: &str) -> Result<String, YtError> {
    let client = Client::builder()
        .user_agent(CHROME_UA)
        .connect_timeout(std::time::Duration::from_secs(10))
        .timeout(std::time::Duration::from_secs(15))
        .build()
        .map_err(|e| YtError::Network(e.to_string()))?;
    let resp = client
        .post(url)
        .header("Content-Type", "application/json+protobuf")
        .header("Accept", "application/json")
        .header("x-goog-api-key", JNN_API_KEY)
        .header("x-user-agent", "grpc-web-javascript/0.1")
        .body(body.to_string())
        .send()
        .await
        .map_err(|e| YtError::Network(e.to_string()))?;
    if !resp.status().is_success() {
        return Err(YtError::Network(format!("JNN HTTP {}", resp.status().as_u16())));
    }
    resp.text().await.map_err(|e| YtError::Network(e.to_string()))
}

fn parse_create_payload(raw: &str) -> Result<String, YtError> {
    let outer: Vec<Value> =
        serde_json::from_str(raw).map_err(|e| YtError::Network(format!("JNN create json: {e}")))?;
    let inner: Value = if let Some(encoded) = outer.get(1).and_then(|v| v.as_str()) {
        let bytes = decode_url_base64(encoded)?;
        let shifted: Vec<u8> = bytes.into_iter().map(|b| b.wrapping_add(97)).collect();
        let text = String::from_utf8(shifted)
            .map_err(|e| YtError::Network(format!("JNN create utf8: {e}")))?;
        serde_json::from_str(&text)
            .map_err(|e| YtError::Network(format!("JNN create inner json: {e}")))?
    } else {
        outer
            .first()
            .cloned()
            .ok_or_else(|| YtError::Network("JNN create empty".into()))?
    };

    let arr = inner
        .as_array()
        .ok_or_else(|| YtError::Network("JNN create inner not array".into()))?;
    let safe_js = arr
        .get(1)
        .and_then(|v| v.as_array())
        .and_then(|a| a.iter().find_map(|x| x.as_str()));
    let safe_url = arr
        .get(2)
        .and_then(|v| v.as_array())
        .and_then(|a| a.iter().find_map(|x| x.as_str()));

    let mut interp = serde_json::Map::new();
    if let Some(s) = safe_js {
        interp.insert(
            "privateDoNotAccessOrElseSafeScriptWrappedValue".into(),
            Value::String(s.into()),
        );
    }
    if let Some(s) = safe_url {
        interp.insert(
            "privateDoNotAccessOrElseTrustedResourceUrlWrappedValue".into(),
            Value::String(s.into()),
        );
    }

    Ok(json!({
        "messageId": arr.first().and_then(|v| v.as_str()).unwrap_or(""),
        "interpreterJavascript": Value::Object(interp),
        "interpreterHash": arr.get(3).and_then(|v| v.as_str()).unwrap_or(""),
        "program": arr.get(4).and_then(|v| v.as_str()).unwrap_or(""),
        "globalName": arr.get(5).and_then(|v| v.as_str()).unwrap_or(""),
        "clientExperimentsStateBlob": arr.get(7).and_then(|v| v.as_str()).unwrap_or(""),
    })
    .to_string())
}

fn decode_url_base64(input: &str) -> Result<Vec<u8>, YtError> {
    let mut normalized = input.replace('-', "+").replace('_', "/").replace('.', "=");
    let rem = normalized.len() % 4;
    if rem != 0 {
        for _ in 0..(4 - rem) {
            normalized.push('=');
        }
    }
    general_purpose::STANDARD
        .decode(normalized)
        .map_err(|e| YtError::Network(format!("JNN base64: {e}")))
}
