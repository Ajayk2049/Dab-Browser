use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum YtError {
    #[error("invalid YouTube URL or video id: {0}")]
    InvalidUrl(String),
    #[error("could not reach YouTube: {0}")]
    Network(String),
    #[error("video unavailable: {0}")]
    Unavailable(String),
    #[error("no downloadable progressive or audio streams found for this video")]
    NoFormats,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum YtKind {
    Video,
    VideoOnly,
    Audio,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct YtFormat {
    pub itag: u64,
    pub label: String,
    pub quality: String,
    pub kind: YtKind,
    pub container: String,
    pub file_name: String,
    pub size_bytes: Option<u64>,
    pub url: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct YtVideo {
    pub video_id: String,
    pub title: String,
    pub author: String,
    pub duration_secs: u64,
    pub thumbnail: String,
    pub formats: Vec<YtFormat>,
}
