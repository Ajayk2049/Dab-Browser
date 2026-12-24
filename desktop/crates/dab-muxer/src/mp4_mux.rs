use crate::mp4_fmp4::{extract_fmp4_samples, SampleMeta};
use crate::MuxError;
use mp4::{MediaConfig, Mp4Config, Mp4Reader, Mp4Sample, Mp4Writer, TrackConfig};
use std::fs::File;
use std::io::{BufReader, BufWriter, Read, Seek, SeekFrom};
use std::path::Path;
use std::str::FromStr;

/// Losslessly remuxes the first video track from `video_path` and the first
/// audio track from `audio_path` into a single playable, interleaved MP4 at
/// `out_path`. Handles both classic (`stbl`) and fragmented (`moof`+`mdat`)
/// ISO BMFF inputs (YouTube adaptive streams are always fragmented MP4).
pub fn mux_mp4(video_path: &Path, audio_path: &Path, out_path: &Path) -> Result<(), MuxError> {
    let mut v_file = File::open(video_path)?;
    let v_size = v_file.metadata()?.len();
    let mut v_reader = Mp4Reader::read_header(BufReader::new(v_file.try_clone()?), v_size)
        .map_err(|e| MuxError::Container(format!("video mp4 header: {e}")))?;

    let mut a_file = File::open(audio_path)?;
    let a_size = a_file.metadata()?.len();
    let mut a_reader = Mp4Reader::read_header(BufReader::new(a_file.try_clone()?), a_size)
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

    let (v_timescale, v_config) = {
        let t = &v_reader.tracks()[&v_track_id];
        (
            t.timescale(),
            TrackConfig {
                track_type: mp4::TrackType::Video,
                timescale: t.timescale(),
                language: t.language().to_string(),
                media_conf: extract_video_config(t)?,
            },
        )
    };
    let (a_timescale, a_config) = {
        let t = &a_reader.tracks()[&a_track_id];
        (
            t.timescale(),
            TrackConfig {
                track_type: mp4::TrackType::Audio,
                timescale: t.timescale(),
                language: t.language().to_string(),
                media_conf: extract_audio_config(t)?,
            },
        )
    };

    // Standard progressive MP4 brands so players don't treat output as DASH init.
    let mp4_config = Mp4Config {
        major_brand: mp4::FourCC::from_str("isom").unwrap(),
        minor_version: 512,
        compatible_brands: vec![
            mp4::FourCC::from_str("isom").unwrap(),
            mp4::FourCC::from_str("iso2").unwrap(),
            mp4::FourCC::from_str("avc1").unwrap(),
            mp4::FourCC::from_str("mp41").unwrap(),
        ],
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

    let v_fmp4 = if v_reader.is_fragmented() {
        Some(extract_fmp4_samples(&mut v_file, v_size, v_track_id, false)?)
    } else {
        None
    };
    let a_fmp4 = if a_reader.is_fragmented() {
        Some(extract_fmp4_samples(&mut a_file, a_size, a_track_id, true)?)
    } else {
        None
    };

    let v_total = v_fmp4
        .as_ref()
        .map(|s| s.len())
        .unwrap_or_else(|| v_reader.sample_count(v_track_id).unwrap_or(0) as usize);
    let a_total = a_fmp4
        .as_ref()
        .map(|s| s.len())
        .unwrap_or_else(|| a_reader.sample_count(a_track_id).unwrap_or(0) as usize);
    if v_total == 0 {
        return Err(MuxError::Container("video input contains 0 samples".into()));
    }
    if a_total == 0 {
        return Err(MuxError::Container("audio input contains 0 samples".into()));
    }

    let v_ts = (v_timescale.max(1)) as f64;
    let a_ts = (a_timescale.max(1)) as f64;
    let (mut vi, mut ai) = (0usize, 0usize);
    let (mut v_buf, mut a_buf) = (Vec::new(), Vec::new());

    let mut v_next =
        read_sample(&mut v_file, &mut v_reader, v_track_id, v_fmp4.as_deref(), vi, &mut v_buf)?;
    let mut a_next =
        read_sample(&mut a_file, &mut a_reader, a_track_id, a_fmp4.as_deref(), ai, &mut a_buf)?;

    while v_next.is_some() || a_next.is_some() {
        let take_video = match (&v_next, &a_next) {
            (Some(v), Some(a)) => (v.start_time as f64 / v_ts) <= (a.start_time as f64 / a_ts),
            (Some(_), None) => true,
            _ => false,
        };
        if take_video {
            let sample = v_next.take().unwrap();
            writer
                .write_sample(1, &sample)
                .map_err(|e| MuxError::Container(format!("write video sample {}: {e}", vi + 1)))?;
            vi += 1;
            v_next = (vi < v_total)
                .then(|| {
                    read_sample(&mut v_file, &mut v_reader, v_track_id, v_fmp4.as_deref(), vi, &mut v_buf)
                })
                .transpose()?
                .flatten();
        } else {
            let sample = a_next.take().unwrap();
            writer
                .write_sample(2, &sample)
                .map_err(|e| MuxError::Container(format!("write audio sample {}: {e}", ai + 1)))?;
            ai += 1;
            a_next = (ai < a_total)
                .then(|| {
                    read_sample(&mut a_file, &mut a_reader, a_track_id, a_fmp4.as_deref(), ai, &mut a_buf)
                })
                .transpose()?
                .flatten();
        }
    }

    writer
        .write_end()
        .map_err(|e| MuxError::Container(format!("write_end: {e}")))?;
    Ok(())
}

fn read_sample(
    file: &mut File,
    reader: &mut Mp4Reader<BufReader<File>>,
    track_id: u32,
    fmp4: Option<&[SampleMeta]>,
    index: usize,
    scratch: &mut Vec<u8>,
) -> Result<Option<Mp4Sample>, MuxError> {
    if let Some(samples) = fmp4 {
        let Some(meta) = samples.get(index) else {
            return Ok(None);
        };
        scratch.resize(meta.size as usize, 0);
        file.seek(SeekFrom::Start(meta.offset))?;
        file.read_exact(scratch)?;
        Ok(Some(Mp4Sample {
            start_time: meta.start_time,
            duration: meta.duration,
            rendering_offset: meta.rendering_offset,
            is_sync: meta.is_sync,
            bytes: mp4::Bytes::copy_from_slice(scratch),
        }))
    } else {
        reader
            .read_sample(track_id, (index + 1) as u32)
            .map_err(|e| MuxError::Container(format!("read sample {}: {e}", index + 1)))
    }
}

fn extract_video_config(track: &mp4::Mp4Track) -> Result<MediaConfig, MuxError> {
    match track
        .media_type()
        .map_err(|e| MuxError::Container(format!("video media_type: {e}")))?
    {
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
    match track
        .media_type()
        .map_err(|e| MuxError::Container(format!("audio media_type: {e}")))?
    {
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
