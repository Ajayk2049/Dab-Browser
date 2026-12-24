pub mod models;
pub mod n_challenge;
pub mod pot_jnn;

pub use models::{YtError, YtFormat, YtKind, YtVideo};

use reqwest::Client;
use serde::Deserialize;
use std::collections::BTreeMap;

struct ClientProfile {
    name: &'static str,
    header_id: &'static str,
    version: &'static str,
    host: &'static str,
    user_agent: &'static str,
    device_make: &'static str,
    device_model: &'static str,
    os_name: &'static str,
    os_version: &'static str,
    android_sdk: Option<u32>,
    platform: Option<&'static str>,
    gvs_pot: bool,
}

/// Client order mirrors Android: `ANDROID_VR` / `VISIONOS` (`gvs_pot: false`),
/// then `ANDROID` / `IOS` (`gvs_pot: true`).
const CLIENT_PROFILES: &[ClientProfile] = &[
    ClientProfile {
        name: "ANDROID_VR",
        header_id: "28",
        version: "1.65.10",
        host: "www.youtube.com",
        user_agent: "com.google.android.apps.youtube.vr.oculus/1.65.10 (Linux; U; Android 12L; eureka-user Build/SQ3A.220605.009.A1) gzip",
        device_make: "Oculus",
        device_model: "Quest 3",
        os_name: "Android",
        os_version: "12L",
        android_sdk: Some(32),
        platform: None,
        gvs_pot: false,
    },
    ClientProfile {
        name: "VISIONOS",
        header_id: "101",
        version: "1.02",
        host: "www.youtube.com",
        user_agent: "com.google.visionos.youtube/1.02(RealityDevice14,1; U; CPU visionOS 25_6_0 like Mac OS X;)",
        device_make: "Apple",
        device_model: "RealityDevice14,1",
        os_name: "visionOS",
        os_version: "25.6.0.23O471",
        android_sdk: None,
        platform: Some("MOBILE"),
        gvs_pot: false,
    },
    ClientProfile {
        name: "IOS",
        header_id: "5",
        version: "21.26.4",
        host: "m.youtube.com",
        user_agent: "com.google.ios.youtube/21.26.4 (iPhone16,2; U; CPU iOS 18_3_2 like Mac OS X;)",
        device_make: "Apple",
        device_model: "iPhone16,2",
        os_name: "iPhone",
        os_version: "18.3.2.22D82",
        android_sdk: None,
        platform: None,
        gvs_pot: true,
    },
    ClientProfile {
        name: "ANDROID",
        header_id: "3",
        version: "20.10.38",
        host: "www.youtube.com",
        user_agent: "com.google.android.youtube/20.10.38 (Linux; U; Android 14) gzip",
        device_make: "Google",
        device_model: "Pixel 8",
        os_name: "Android",
        os_version: "14",
        android_sdk: Some(34),
        platform: None,
        gvs_pot: true,
    },
];

/// Fetches metadata and direct stream URLs using YouTube's Innertube player
/// endpoint without a pre-minted BotGuard PoToken.
pub async fn fetch(url_or_id: &str) -> Result<YtVideo, YtError> {
    fetch_with_tokens(url_or_id, None, None).await
}

/// Fetches metadata and direct stream URLs with optional `(visitor_data, po_token)`
/// matching Dab Browser Android's `YoutubeDownloader`: binds `serviceIntegrityDimensions.poToken`
/// and `X-Goog-Visitor-Id` on the player request, attaches URL-encoded `&pot=` only on
/// `gvs_pot` clients (`IOS`, `ANDROID`), and probes both byte `0` and `90%` of `clen`.
pub async fn fetch_with_tokens(
    url_or_id: &str,
    visitor_data_in: Option<&str>,
    po_token: Option<&str>,
) -> Result<YtVideo, YtError> {
    let video_id = extract_video_id(url_or_id)
        .ok_or_else(|| YtError::InvalidUrl(url_or_id.trim().to_string()))?;

    let fetched_vd = match visitor_data_in.filter(|s| !s.is_empty()) {
        Some(v) => Some(v.to_string()),
        None => pot_jnn::fetch_visitor_data(&video_id).await.ok(),
    };
    let pot = po_token.filter(|s| !s.is_empty());

    // When we have a visitorData-bound PoToken, prefer `gvs_pot` clients first
    // (mirrors Android's IOS -> VISIONOS -> ANDROID_VR -> ANDROID strategy).
    let order: Vec<&ClientProfile> = if pot.is_some() {
        let mut v: Vec<&ClientProfile> = CLIENT_PROFILES.iter().filter(|c| c.gvs_pot).collect();
        v.extend(CLIENT_PROFILES.iter().filter(|c| !c.gvs_pot));
        v
    } else {
        CLIENT_PROFILES.iter().collect()
    };

    let mut errors = Vec::new();
    let mut fallback: Option<YtVideo> = None;
    for profile in order {
        match fetch_with_profile(&video_id, profile, fetched_vd.as_deref(), pot).await {
            Ok(mut video) => {
                if profile.gvs_pot {
                    if let Some(p) = pot {
                        for fmt in &mut video.formats {
                            fmt.url = pot_jnn::append_pot_param(&fmt.url, p);
                        }
                    }
                }
                let probe_target = video
                    .formats
                    .iter()
                    .find(|f| f.kind == YtKind::VideoOnly)
                    .or_else(|| video.formats.first())
                    .map(|f| (f.url.as_str(), f.size_bytes));
                let ok = match probe_target {
                    Some((u, sz)) => probe_stream_ok(u, profile.user_agent, sz).await,
                    None => true,
                };
                if ok {
                    eprintln!(
                        "[dab-yt] selected client={} (gvs_pot={}, has_pot={})",
                        profile.name,
                        profile.gvs_pot,
                        pot.is_some()
                    );
                    return Ok(video);
                }
                eprintln!("[dab-yt] client={} failed stream tail probe (HTTP 403)", profile.name);
                errors.push(format!("{}: stream probe HTTP 403", profile.name));
                if fallback.is_none() {
                    fallback = Some(video);
                }
            }
            Err(err) => {
                eprintln!("[dab-yt] client={} error: {err}", profile.name);
                errors.push(format!("{}: {err}", profile.name));
            }
        }
    }
    if let Some(video) = fallback {
        return Ok(video);
    }
    Err(YtError::Network(errors.join(" | ")))
}

async fn probe_stream_ok(url: &str, user_agent: &str, size_bytes: Option<u64>) -> bool {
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

async fn fetch_visitor_data(video_id: &str) -> Result<String, YtError> {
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

async fn fetch_with_profile(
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

fn build_video(fallback_id: String, resp: PlayerResponse) -> Result<YtVideo, YtError> {
    if let Some(status) = &resp.playability_status {
        if let Some(state) = &status.status {
            if state != "OK" {
                let reason = status
                    .reason
                    .clone()
                    .filter(|s| !s.trim().is_empty())
                    .unwrap_or_else(|| state.clone());
                return Err(YtError::Unavailable(reason));
            }
        }
    }
    let details = resp
        .video_details
        .ok_or_else(|| YtError::Unavailable("missing video details".to_string()))?;
    let title = if details.title.trim().is_empty() {
        "YouTube video".to_string()
    } else {
        details.title.trim().to_string()
    };
    let author = if details.author.trim().is_empty() {
        "YouTube".to_string()
    } else {
        details.author.trim().to_string()
    };
    let video_id = if details.video_id.trim().is_empty() {
        fallback_id
    } else {
        details.video_id.clone()
    };
    let duration_secs = details.length_seconds.parse::<u64>().unwrap_or(0);
    let thumbnails: Vec<&Thumbnail> = details
        .thumbnails
        .iter()
        .chain(
            details
                .thumbnail
                .iter()
                .flat_map(|list| list.thumbnails.iter()),
        )
        .collect();
    let thumbnail = thumbnails
        .iter()
        .max_by_key(|t| t.width.unwrap_or(0) * t.height.unwrap_or(0))
        .map(|t| t.url.clone())
        .filter(|u| !u.trim().is_empty())
        .unwrap_or_else(|| format!("https://i.ytimg.com/vi/{video_id}/hqdefault.jpg"));

    let streaming = resp.streaming_data.unwrap_or_default();
    let formats = collect_formats(&streaming, &title, &video_id);
    if formats.is_empty() {
        return Err(YtError::NoFormats);
    }
    Ok(YtVideo {
        video_id,
        title,
        author,
        duration_secs,
        thumbnail,
        formats,
    })
}

fn collect_formats(streaming: &StreamingData, title: &str, video_id: &str) -> Vec<YtFormat> {
    let mut progressive: BTreeMap<u64, ((u8, u64), YtFormat)> = BTreeMap::new();
    let mut video_only: BTreeMap<(u64, u8), ((u8, u64), YtFormat)> = BTreeMap::new();
    let mut audio: BTreeMap<u64, ((u8, u64), YtFormat)> = BTreeMap::new();

    for format in streaming
        .formats
        .iter()
        .chain(streaming.adaptive_formats.iter())
    {
        let Some(url) = format.url.as_deref().filter(|u| u.starts_with("http")) else {
            continue;
        };
        let Some((mime_type, container)) = parse_mime(&format.mime_type) else {
            continue;
        };
        if !matches!(container.as_str(), "mp4" | "webm" | "3gp") {
            continue;
        }
        let size_bytes = format
            .content_length
            .as_deref()
            .and_then(|s| s.parse::<u64>().ok())
            .filter(|n| *n > 0);

        let is_audio_mime = mime_type == "audio";
        let is_video_mime = mime_type == "video";
        let has_audio_codec = has_audio_codec(&format.mime_type);

        if is_video_mime && has_audio_codec {
            let Some(height) = format.height.filter(|h| *h > 0) else {
                continue;
            };
            let label = format
                .quality_label
                .clone()
                .filter(|s| !s.trim().is_empty())
                .unwrap_or_else(|| format!("{height}p"));
            let candidate = YtFormat {
                itag: format.itag,
                label: format_video_label(&label, height, format.fps),
                quality: format
                    .quality
                    .clone()
                    .unwrap_or_else(|| format!("{height}p")),
                kind: YtKind::Video,
                container: container.clone(),
                file_name: suggested_name(title, video_id, "", &container),
                size_bytes,
                url: url.to_string(),
            };
            // Prefer mp4, then higher bitrate for each muxed resolution.
            let score = (u8::from(container == "mp4"), format.bitrate.unwrap_or(0));
            let replace = progressive
                .get(&height)
                .map(|(old, _)| score > *old)
                .unwrap_or(true);
            if replace {
                progressive.insert(height, (score, candidate));
            }
        } else if is_video_mime && !has_audio_codec {
            let Some(height) = format.height.filter(|h| *h > 0) else {
                continue;
            };
            let label = format
                .quality_label
                .clone()
                .filter(|s| !s.trim().is_empty())
                .unwrap_or_else(|| format!("{height}p"));
            let ext = if container == "webm" { "webm" } else { "mp4" };
            let candidate = YtFormat {
                itag: format.itag,
                label: format_video_label(&label, height, format.fps),
                quality: format
                    .quality
                    .clone()
                    .unwrap_or_else(|| format!("{height}p")),
                kind: YtKind::VideoOnly,
                container: container.clone(),
                file_name: suggested_name(title, video_id, &format!("{height}p video only"), ext),
                size_bytes,
                url: url.to_string(),
            };
            let score = (u8::from(container == "mp4"), format.bitrate.unwrap_or(0));
            let key = (height, 0u8);
            let replace = video_only
                .get(&key)
                .map(|(old, _)| score > *old)
                .unwrap_or(true);
            if replace {
                video_only.insert(key, (score, candidate));
            }
        } else if is_audio_mime {
            let raw_bitrate = format
                .bitrate
                .or(format.average_bitrate)
                .unwrap_or(1)
                .max(1);
            let kbps = if raw_bitrate > 10_000 {
                raw_bitrate / 1000
            } else {
                raw_bitrate
            };
            let bucket = kbps - (kbps % 8);
            let is_aac = format.mime_type.contains("mp4a");
            let ext = if is_aac { "m4a" } else { "webm" };
            let candidate = YtFormat {
                itag: format.itag,
                label: format_audio_label(kbps, is_aac),
                quality: format
                    .audio_quality
                    .clone()
                    .unwrap_or_else(|| format!("{kbps} kbps")),
                kind: YtKind::Audio,
                container: ext.to_string(),
                file_name: suggested_name(title, video_id, &format!("{kbps} kbps"), ext),
                size_bytes,
                url: url.to_string(),
            };
            let score = (u8::from(is_aac), raw_bitrate);
            let replace = audio
                .get(&bucket)
                .map(|(old, _)| score > *old)
                .unwrap_or(true);
            if replace {
                audio.insert(bucket, (score, candidate));
            }
        }
    }

    let mut out: Vec<YtFormat> = progressive.into_values().rev().map(|(_, f)| f).collect();

    let mut video_formats: Vec<YtFormat> = video_only.into_values().rev().map(|(_, f)| f).collect();
    video_formats.truncate(6);

    let mut audio_entries: Vec<(u64, YtFormat)> = audio
        .into_iter()
        .map(|(bucket, (_, f))| (bucket, f))
        .collect();
    audio_entries.sort_by(|a, b| b.0.cmp(&a.0));
    let audio_formats: Vec<YtFormat> = audio_entries.into_iter().take(4).map(|(_, f)| f).collect();

    out.extend(video_formats);
    out.extend(audio_formats);
    out
}

fn parse_mime(mime: &str) -> Option<(String, String)> {
    let main = mime.split(';').next()?.trim().to_ascii_lowercase();
    let mut parts = main.split('/');
    let kind = parts.next()?.to_string();
    let subtype = parts.next()?.to_string();
    Some((kind, subtype))
}

fn has_audio_codec(mime: &str) -> bool {
    let lower = mime.to_ascii_lowercase();
    let codecs = lower
        .split("codecs=")
        .nth(1)
        .unwrap_or("")
        .trim_matches('"');
    if codecs.is_empty() {
        return lower.starts_with("audio/");
    }
    codecs.split(',').any(|c| {
        let c = c.trim();
        c.starts_with("mp4a") || c.starts_with("opus") || c.starts_with("vorbis")
    })
}

fn format_video_label(label: &str, height: u64, fps: Option<u64>) -> String {
    let mut out = if label.to_ascii_lowercase().contains('p') {
        label.to_string()
    } else {
        format!("{height}p")
    };
    if fps.is_some_and(|f| f >= 50) && !out.contains("60fps") {
        out.push_str(" · 60fps");
    }
    out
}

fn format_audio_label(kbps: u64, is_aac: bool) -> String {
    let codec = if is_aac { "AAC" } else { "Opus" };
    format!("{codec} · {kbps} kbps")
}

fn suggested_name(title: &str, video_id: &str, suffix: &str, ext: &str) -> String {
    let cleaned: String = title
        .chars()
        .map(|c| match c {
            '<' | '>' | ':' | '"' | '/' | '\\' | '|' | '?' | '*' => ' ',
            c if c.is_control() => ' ',
            c => c,
        })
        .collect();
    let trimmed = cleaned.split_whitespace().collect::<Vec<_>>().join(" ");
    let base = if trimmed.is_empty() {
        video_id.to_string()
    } else {
        trimmed.chars().take(72).collect::<String>()
    };
    let base = base.trim();
    if suffix.is_empty() {
        format!("{base}.{ext}")
    } else {
        format!("{base} ({suffix}).{ext}")
    }
}

pub fn extract_video_id_pub(input: &str) -> Option<String> {
    extract_video_id(input)
}

fn extract_video_id(input: &str) -> Option<String> {
    let trimmed = input.trim();
    if trimmed.is_empty() {
        return None;
    }
    if trimmed.len() == 11
        && trimmed
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
    {
        return Some(trimmed.to_string());
    }
    let lower = trimmed.to_ascii_lowercase();
    if !lower.contains("youtube.com/")
        && !lower.contains("youtu.be/")
        && !lower.contains("youtube-nocookie.com/")
    {
        return None;
    }
    let without_scheme = trimmed
        .split_once("://")
        .map(|(_, rest)| rest)
        .unwrap_or(trimmed);
    let host_and_path = without_scheme
        .split(['?', '#'])
        .next()
        .unwrap_or(without_scheme);
    let mut segments = host_and_path.split('/');
    let host = segments.next().unwrap_or("").to_ascii_lowercase();
    let mut path_parts: Vec<&str> = segments.filter(|s| !s.is_empty()).collect();

    let candidate = if host.contains("youtu.be") {
        path_parts.first().copied()
    } else {
        // youtube.com/watch?v=..., /shorts/ID, /embed/ID, /live/ID, /v/ID
        if let Some(pos) = lower.find("v=") {
            let after = &trimmed[pos + 2..];
            Some(after.split(['&', '#']).next().unwrap_or(""))
        } else if path_parts.len() >= 2
            && matches!(path_parts[0], "shorts" | "embed" | "live" | "v")
        {
            Some(path_parts.remove(1))
        } else if path_parts.first().is_some_and(|p| p.len() == 11) {
            path_parts.first().copied()
        } else {
            None
        }
    }?;
    let id = candidate.split(['&', '#', '?']).next().unwrap_or(candidate);
    if id.len() == 11
        && id
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
    {
        Some(id.to_string())
    } else {
        None
    }
}

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
struct PlayerResponse {
    playability_status: Option<PlayabilityStatus>,
    video_details: Option<VideoDetails>,
    streaming_data: Option<StreamingData>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct PlayabilityStatus {
    status: Option<String>,
    reason: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct VideoDetails {
    #[serde(default)]
    video_id: String,
    #[serde(default)]
    title: String,
    #[serde(default)]
    author: String,
    #[serde(default)]
    length_seconds: String,
    #[serde(default)]
    thumbnails: Vec<Thumbnail>,
    #[serde(default)]
    thumbnail: Option<ThumbnailList>,
}

#[derive(Debug, Deserialize)]
struct ThumbnailList {
    #[serde(default)]
    thumbnails: Vec<Thumbnail>,
}

#[derive(Debug, Deserialize)]
struct Thumbnail {
    url: String,
    width: Option<u64>,
    height: Option<u64>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
struct StreamingData {
    #[serde(default)]
    formats: Vec<RawFormat>,
    #[serde(default)]
    adaptive_formats: Vec<RawFormat>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct RawFormat {
    itag: u64,
    mime_type: String,
    bitrate: Option<u64>,
    average_bitrate: Option<u64>,
    height: Option<u64>,
    #[serde(rename = "qualityLabel")]
    quality_label: Option<String>,
    quality: Option<String>,
    fps: Option<u64>,
    content_length: Option<String>,
    audio_quality: Option<String>,
    url: Option<String>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extracts_video_ids_from_supported_urls() {
        assert_eq!(
            extract_video_id("https://www.youtube.com/watch?v=dQw4w9WgXcQ").as_deref(),
            Some("dQw4w9WgXcQ")
        );
        assert_eq!(
            extract_video_id("https://youtu.be/dQw4w9WgXcQ?t=42").as_deref(),
            Some("dQw4w9WgXcQ")
        );
        assert_eq!(
            extract_video_id("https://www.youtube.com/shorts/dQw4w9WgXcQ").as_deref(),
            Some("dQw4w9WgXcQ")
        );
        assert_eq!(
            extract_video_id("dQw4w9WgXcQ").as_deref(),
            Some("dQw4w9WgXcQ")
        );
        assert_eq!(
            extract_video_id("https://example.com/watch?v=dQw4w9WgXcQ"),
            None
        );
        assert_eq!(
            extract_video_id("https://www.youtube.com/watch?v=short"),
            None
        );
    }

    #[test]
    fn builds_safe_suggested_file_names() {
        assert_eq!(
            suggested_name("A/B: Test? Video", "abc", "", "mp4"),
            "A B Test Video.mp4"
        );
        assert_eq!(
            suggested_name("A/B: Test? Video", "abc", "1080p video only", "mp4"),
            "A B Test Video (1080p video only).mp4"
        );
        assert_eq!(
            suggested_name("   ", "abc", "128 kbps", "m4a"),
            "abc (128 kbps).m4a"
        );
    }

    #[test]
    fn classifies_formats_and_mime_codecs() {
        assert!(has_audio_codec(
            "video/mp4; codecs=\"avc1.42001E, mp4a.40.2\""
        ));
        assert!(!has_audio_codec("video/mp4; codecs=\"avc1.640028\""));
        assert!(has_audio_codec("audio/webm; codecs=\"opus\""));
        assert_eq!(
            parse_mime("audio/mp4; codecs=\"mp4a.40.2\""),
            Some(("audio".into(), "mp4".into()))
        );

        let raw = r#"{
          "playabilityStatus": { "status": "OK" },
          "videoDetails": {
            "videoId": "dQw4w9WgXcQ", "title": "Test Video", "author": "Tester",
            "lengthSeconds": "213", "thumbnails": [{ "url": "https://i.ytimg.com/a.jpg", "width": 480, "height": 360 }]
          },
          "streamingData": {
            "formats": [
              { "itag": 18, "mimeType": "video/mp4; codecs=\"avc1.42001E, mp4a.40.2\"", "bitrate": 444000, "height": 360, "qualityLabel": "360p", "quality": "medium", "url": "https://example.com/v360" }
            ],
            "adaptiveFormats": [
              { "itag": 137, "mimeType": "video/mp4; codecs=\"avc1.640028\"", "bitrate": 4334000, "height": 1080, "qualityLabel": "1080p", "quality": "hd1080", "contentLength": "80911999", "url": "https://example.com/v1080" },
              { "itag": 140, "mimeType": "audio/mp4; codecs=\"mp4a.40.2\"", "bitrate": 130677, "quality": "tiny", "contentLength": "3449447", "audioQuality": "AUDIO_QUALITY_MEDIUM", "url": "https://example.com/a128" }
            ]
          }
        }"#;
        let resp: PlayerResponse = serde_json::from_str(raw).unwrap();
        let video = build_video("dQw4w9WgXcQ".into(), resp).unwrap();
        assert_eq!(video.title, "Test Video");
        assert_eq!(video.duration_secs, 213);
        assert_eq!(video.formats.len(), 3);
        assert_eq!(video.formats[0].kind, YtKind::Video);
        assert_eq!(video.formats[1].kind, YtKind::VideoOnly);
        assert_eq!(video.formats[1].size_bytes, Some(80911999));
        assert_eq!(video.formats[2].kind, YtKind::Audio);
        assert_eq!(video.formats[2].file_name, "Test Video (130 kbps).m4a");
    }

    #[tokio::test]
    async fn live_fetch_when_requested() {
        let Ok(url) = std::env::var("DAB_YT_LIVE_URL") else {
            return;
        };
        let video = fetch(&url).await.expect("live YouTube fetch");
        assert!(!video.title.is_empty());
        assert!(!video.formats.is_empty());
        eprintln!(
            "fetched '{}' by {} with {} formats: {:?}",
            video.title,
            video.author,
            video.formats.len(),
            video
                .formats
                .iter()
                .map(|f| format!("{:?}:{}:{}", f.kind, f.label, f.container))
                .collect::<Vec<_>>()
        );
    }
}
