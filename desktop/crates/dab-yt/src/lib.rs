mod formats;
mod innertube;
pub mod models;
pub mod n_challenge;
pub mod pot_jnn;
mod response;

pub use models::{YtError, YtFormat, YtKind, YtVideo};

use innertube::{fetch_with_profile, probe_stream_ok};

pub(crate) struct ClientProfile {
    pub(crate) name: &'static str,
    pub(crate) header_id: &'static str,
    pub(crate) version: &'static str,
    pub(crate) host: &'static str,
    pub(crate) user_agent: &'static str,
    pub(crate) device_make: &'static str,
    pub(crate) device_model: &'static str,
    pub(crate) os_name: &'static str,
    pub(crate) os_version: &'static str,
    pub(crate) android_sdk: Option<u32>,
    pub(crate) platform: Option<&'static str>,
    pub(crate) gvs_pot: bool,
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
    } else if let Some(pos) = lower.find("v=") {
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

#[cfg(test)]
mod tests {
    use super::formats::{build_video, has_audio_codec, parse_mime, suggested_name};
    use super::response::PlayerResponse;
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
