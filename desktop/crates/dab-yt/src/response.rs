use serde::Deserialize;

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct PlayerResponse {
    pub(crate) playability_status: Option<PlayabilityStatus>,
    pub(crate) video_details: Option<VideoDetails>,
    pub(crate) streaming_data: Option<StreamingData>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct PlayabilityStatus {
    pub(crate) status: Option<String>,
    pub(crate) reason: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct VideoDetails {
    #[serde(default)]
    pub(crate) video_id: String,
    #[serde(default)]
    pub(crate) title: String,
    #[serde(default)]
    pub(crate) author: String,
    #[serde(default)]
    pub(crate) length_seconds: String,
    #[serde(default)]
    pub(crate) thumbnails: Vec<Thumbnail>,
    #[serde(default)]
    pub(crate) thumbnail: Option<ThumbnailList>,
}

#[derive(Debug, Deserialize)]
pub(crate) struct ThumbnailList {
    #[serde(default)]
    pub(crate) thumbnails: Vec<Thumbnail>,
}

#[derive(Debug, Deserialize)]
pub(crate) struct Thumbnail {
    pub(crate) url: String,
    pub(crate) width: Option<u64>,
    pub(crate) height: Option<u64>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct StreamingData {
    #[serde(default)]
    pub(crate) formats: Vec<RawFormat>,
    #[serde(default)]
    pub(crate) adaptive_formats: Vec<RawFormat>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct RawFormat {
    pub(crate) itag: u64,
    pub(crate) mime_type: String,
    pub(crate) bitrate: Option<u64>,
    pub(crate) average_bitrate: Option<u64>,
    pub(crate) height: Option<u64>,
    #[serde(rename = "qualityLabel")]
    pub(crate) quality_label: Option<String>,
    pub(crate) quality: Option<String>,
    pub(crate) fps: Option<u64>,
    pub(crate) content_length: Option<String>,
    pub(crate) audio_quality: Option<String>,
    pub(crate) url: Option<String>,
}
