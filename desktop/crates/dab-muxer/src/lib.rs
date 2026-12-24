mod mp4_fmp4;
#[cfg(test)]
mod mp4_fmp4_tests;
mod mp4_mux;
mod webm_ebml;
mod webm_mux;

use std::path::Path;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum MuxError {
    #[error("io error: {0}")]
    Io(#[from] std::io::Error),
    #[error("container error: {0}")]
    Container(String),
    #[error("unsupported codec: {0}")]
    UnsupportedCodec(String),
}

/// Losslessly muxes a video-only file and an audio-only file into a single
/// playable container at `out_path`, choosing MP4 or WebM based on extension.
pub fn mux(video_path: &Path, audio_path: &Path, out_path: &Path) -> Result<(), MuxError> {
    let ext = out_path
        .extension()
        .and_then(|e| e.to_str())
        .map(|s| s.to_ascii_lowercase())
        .unwrap_or_default();
    match ext.as_str() {
        "webm" => webm_mux::mux_webm(video_path, audio_path, out_path),
        _ => mp4_mux::mux_mp4(video_path, audio_path, out_path),
    }
}
