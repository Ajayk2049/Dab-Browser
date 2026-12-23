use crate::MuxError;
use mp4::{MediaConfig, Mp4Config, Mp4Reader, Mp4Writer, TrackConfig};
use std::fs::File;
use std::io::{BufReader, BufWriter};
use std::path::Path;

/// Losslessly remuxes the first video track from `video_path` and the first
/// audio track from `audio_path` into a single playable MP4 at `out_path`.
pub fn mux_mp4(video_path: &Path, audio_path: &Path, out_path: &Path) -> Result<(), MuxError> {
    let v_file = File::open(video_path)?;
    let v_size = v_file.metadata()?.len();
    let mut v_reader = Mp4Reader::read_header(BufReader::new(v_file), v_size)
        .map_err(|e| MuxError::Container(format!("video mp4 header: {e}")))?;

    let a_file = File::open(audio_path)?;
    let a_size = a_file.metadata()?.len();
    let mut a_reader = Mp4Reader::read_header(BufReader::new(a_file), a_size)
        .map_err(|e| MuxError::Container(format!("audio mp4 header: {e}")))?;

    let v_track_id = v_reader
        .tracks()
        .values()
        .find(|t| t.track_type().ok() == Some(mp4::TrackType::Video))
        .map(|t| t.track_id())
        .ok_or_else(|| MuxError::Container("no video track found in input MP4".into()))?;
    let a_track_id = a_reader
        .tracks()
        .values()
        .find(|t| t.track_type().ok() == Some(mp4::TrackType::Audio))
        .map(|t| t.track_id())
        .ok_or_else(|| MuxError::Container("no audio track found in input M4A".into()))?;

    let v_config = {
        let t = &v_reader.tracks()[&v_track_id];
        TrackConfig {
            track_type: mp4::TrackType::Video,
            timescale: t.timescale(),
            language: t.language().to_string(),
            media_conf: extract_video_config(t)?,
        }
    };
    let a_config = {
        let t = &a_reader.tracks()[&a_track_id];
        TrackConfig {
            track_type: mp4::TrackType::Audio,
            timescale: t.timescale(),
            language: t.language().to_string(),
            media_conf: extract_audio_config(t)?,
        }
    };

    let mp4_config = Mp4Config {
        major_brand: *v_reader.major_brand(),
        minor_version: v_reader.minor_version(),
        compatible_brands: v_reader.compatible_brands().to_vec(),
        timescale: v_reader.timescale(),
    };

    let out_file = File::create(out_path)?;
    let mut writer = Mp4Writer::write_start(BufWriter::new(out_file), &mp4_config)
        .map_err(|e| MuxError::Container(format!("write_start: {e}")))?;

    writer
        .add_track(&v_config)
        .map_err(|e| MuxError::Container(format!("add video track: {e}")))?;
    writer
        .add_track(&a_config)
        .map_err(|e| MuxError::Container(format!("add audio track: {e}")))?;

    let v_count = v_reader.sample_count(v_track_id).unwrap_or(0);
    for idx in 1..=v_count {
        if let Some(sample) = v_reader
            .read_sample(v_track_id, idx)
            .map_err(|e| MuxError::Container(format!("read video sample {idx}: {e}")))?
        {
            writer
                .write_sample(1, &sample)
                .map_err(|e| MuxError::Container(format!("write video sample {idx}: {e}")))?;
        }
    }

    let a_count = a_reader.sample_count(a_track_id).unwrap_or(0);
    for idx in 1..=a_count {
        if let Some(sample) = a_reader
            .read_sample(a_track_id, idx)
            .map_err(|e| MuxError::Container(format!("read audio sample {idx}: {e}")))?
        {
            writer
                .write_sample(2, &sample)
                .map_err(|e| MuxError::Container(format!("write audio sample {idx}: {e}")))?;
        }
    }

    writer
        .write_end()
        .map_err(|e| MuxError::Container(format!("write_end: {e}")))?;
    Ok(())
}

fn extract_video_config(track: &mp4::Mp4Track) -> Result<MediaConfig, MuxError> {
    let media_type = track
        .media_type()
        .map_err(|e| MuxError::Container(format!("video media_type: {e}")))?;
    match media_type {
        mp4::MediaType::H264 => Ok(MediaConfig::AvcConfig(mp4::AvcConfig {
            width: track.width(),
            height: track.height(),
            seq_param_set: track
                .sequence_parameter_set()
                .map_err(|e| MuxError::Container(format!("sps: {e}")))?
                .to_vec(),
            pic_param_set: track
                .picture_parameter_set()
                .map_err(|e| MuxError::Container(format!("pps: {e}")))?
                .to_vec(),
        })),
        mp4::MediaType::H265 => Ok(MediaConfig::HevcConfig(mp4::HevcConfig {
            width: track.width(),
            height: track.height(),
        })),
        mp4::MediaType::VP9 => Ok(MediaConfig::Vp9Config(mp4::Vp9Config {
            width: track.width(),
            height: track.height(),
        })),
        other => Err(MuxError::UnsupportedCodec(format!("{other:?}"))),
    }
}

fn extract_audio_config(track: &mp4::Mp4Track) -> Result<MediaConfig, MuxError> {
    let media_type = track
        .media_type()
        .map_err(|e| MuxError::Container(format!("audio media_type: {e}")))?;
    match media_type {
        mp4::MediaType::AAC => Ok(MediaConfig::AacConfig(mp4::AacConfig {
            bitrate: track.bitrate(),
            profile: track
                .audio_profile()
                .map_err(|e| MuxError::Container(format!("aac profile: {e}")))?,
            freq_index: track
                .sample_freq_index()
                .map_err(|e| MuxError::Container(format!("aac freq_index: {e}")))?,
            chan_conf: track
                .channel_config()
                .map_err(|e| MuxError::Container(format!("aac chan_conf: {e}")))?,
        })),
        other => Err(MuxError::UnsupportedCodec(format!("{other:?}"))),
    }
}
