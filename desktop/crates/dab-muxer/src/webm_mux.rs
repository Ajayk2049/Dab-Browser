use crate::webm_ebml::{
    encode_uint, parse_webm, rewrite_simple_block, rewrite_track_number, write_element, ID_CLUSTER,
    ID_EBML, ID_INFO, ID_SEGMENT, ID_SIMPLE_BLOCK, ID_TIMECODE, ID_TRACKS, ID_TRACK_ENTRY,
};
use crate::MuxError;
use std::fs::File;
use std::io::{Read, Write};
use std::path::Path;

/// Losslessly remuxes a WebM video-only file and a WebM audio-only file into a
/// single playable WebM container with interleaved, timecode-ordered clusters.
pub fn mux_webm(video_path: &Path, audio_path: &Path, out_path: &Path) -> Result<(), MuxError> {
    let mut v_buf = Vec::new();
    File::open(video_path)?.read_to_end(&mut v_buf)?;
    let mut a_buf = Vec::new();
    File::open(audio_path)?.read_to_end(&mut a_buf)?;

    let video = parse_webm(&v_buf)?;
    let audio = parse_webm(&a_buf)?;

    let v_track = video
        .track_entries
        .first()
        .ok_or_else(|| MuxError::Container("no track entry in video WebM".into()))?;
    let a_track = audio
        .track_entries
        .first()
        .ok_or_else(|| MuxError::Container("no track entry in audio WebM".into()))?;

    let mut tracks_body = Vec::new();
    write_element(
        &mut tracks_body,
        ID_TRACK_ENTRY,
        &rewrite_track_number(v_track, 1),
    )?;
    write_element(
        &mut tracks_body,
        ID_TRACK_ENTRY,
        &rewrite_track_number(a_track, 2),
    )?;

    let mut segment_body = Vec::new();
    write_element(&mut segment_body, ID_INFO, &video.info_body)?;
    write_element(&mut segment_body, ID_TRACKS, &tracks_body)?;

    // Collect all blocks keyed by normalized absolute timecode (video scale).
    let v_scale = video.timecode_scale.max(1) as f64;
    let a_scale = audio.timecode_scale.max(1) as f64;
    let mut blocks: Vec<(u64, u8, Vec<u8>)> = Vec::new();
    for (cluster_tc, items) in video.clusters {
        for (rel_tc, block) in items {
            blocks.push((cluster_tc.saturating_add(rel_tc), 1, block));
        }
    }
    for (cluster_tc, items) in audio.clusters {
        for (rel_tc, block) in items {
            let raw = cluster_tc.saturating_add(rel_tc);
            let scaled = if video.timecode_scale == audio.timecode_scale {
                raw
            } else {
                ((raw as f64) * (a_scale / v_scale)).round() as u64
            };
            blocks.push((scaled, 2, block));
        }
    }
    blocks.sort_by_key(|(tc, track, _)| (*tc, *track));

    // Group blocks into ~1000-unit clusters so seeking stays snappy.
    let mut idx = 0;
    while idx < blocks.len() {
        let cluster_tc = blocks[idx].0;
        let mut cluster_body = Vec::new();
        write_element(&mut cluster_body, ID_TIMECODE, &encode_uint(cluster_tc))?;

        while idx < blocks.len() && blocks[idx].0.saturating_sub(cluster_tc) < 1000 {
            let (abs_tc, track_no, mut block) =
                (blocks[idx].0, blocks[idx].1, blocks[idx].2.clone());
            let rel = abs_tc.saturating_sub(cluster_tc).min(i16::MAX as u64) as i16;
            rewrite_simple_block(&mut block, track_no, rel);
            write_element(&mut cluster_body, ID_SIMPLE_BLOCK, &block)?;
            idx += 1;
        }
        write_element(&mut segment_body, ID_CLUSTER, &cluster_body)?;
    }

    let mut out = File::create(out_path)?;
    write_element(&mut out, ID_EBML, &video.ebml_header)?;
    write_element(&mut out, ID_SEGMENT, &segment_body)?;
    out.flush()?;
    Ok(())
}
