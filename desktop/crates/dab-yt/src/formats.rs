use std::collections::BTreeMap;

use crate::models::{YtError, YtFormat, YtKind, YtVideo};
use crate::response::{PlayerResponse, StreamingData, Thumbnail};

pub(crate) fn build_video(fallback_id: String, resp: PlayerResponse) -> Result<YtVideo, YtError> {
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
        let has_audio = has_audio_codec(&format.mime_type);

        if is_video_mime && has_audio {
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
            let score = (u8::from(container == "mp4"), format.bitrate.unwrap_or(0));
            let replace = progressive
                .get(&height)
                .map(|(old, _)| score > *old)
                .unwrap_or(true);
            if replace {
                progressive.insert(height, (score, candidate));
            }
        } else if is_video_mime && !has_audio {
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

pub(crate) fn parse_mime(mime: &str) -> Option<(String, String)> {
    let main = mime.split(';').next()?.trim().to_ascii_lowercase();
    let mut parts = main.split('/');
    let kind = parts.next()?.to_string();
    let subtype = parts.next()?.to_string();
    Some((kind, subtype))
}

pub(crate) fn has_audio_codec(mime: &str) -> bool {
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

pub(crate) fn suggested_name(title: &str, video_id: &str, suffix: &str, ext: &str) -> String {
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
