use crate::MuxError;
use std::fs::File;
use std::io::{Read, Write};
use std::path::Path;

const ID_EBML: u32 = 0x1A45_DFA3;
const ID_SEGMENT: u32 = 0x1853_8067;
const ID_INFO: u32 = 0x1549_A966;
const ID_TRACKS: u32 = 0x1654_AE6B;
const ID_TRACK_ENTRY: u32 = 0xAE;
const ID_TRACK_NUMBER: u32 = 0xD7;
const ID_CLUSTER: u32 = 0x1F43_B675;
const ID_TIMECODE: u32 = 0xE7;
const ID_SIMPLE_BLOCK: u32 = 0xA3;

struct ParsedWebm {
    ebml_header: Vec<u8>,
    info_body: Vec<u8>,
    track_entries: Vec<Vec<u8>>,
    clusters: Vec<(u64, Vec<(u64, Vec<u8>)>)>,
}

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

    // Collect all SimpleBlocks keyed by absolute timecode and track number.
    let mut blocks: Vec<(u64, u8, Vec<u8>)> = Vec::new();
    for (cluster_tc, items) in video.clusters {
        for (rel_tc, block) in items {
            blocks.push((cluster_tc.saturating_add(rel_tc), 1, block));
        }
    }
    for (cluster_tc, items) in audio.clusters {
        for (rel_tc, block) in items {
            blocks.push((cluster_tc.saturating_add(rel_tc), 2, block));
        }
    }
    blocks.sort_by_key(|(tc, track, _)| (*tc, *track));

    // Group blocks into ~1000-unit clusters so seeking stays snappy.
    let mut idx = 0;
    while idx < blocks.len() {
        let cluster_tc = blocks[idx].0;
        let mut cluster_body = Vec::new();
        let tc_bytes = encode_uint(cluster_tc);
        write_element(&mut cluster_body, ID_TIMECODE, &tc_bytes)?;

        while idx < blocks.len() && blocks[idx].0.saturating_sub(cluster_tc) < 1000 {
            let (abs_tc, track_no, mut block) = (blocks[idx].0, blocks[idx].1, blocks[idx].2.clone());
            let rel = (abs_tc.saturating_sub(cluster_tc)).min(i16::MAX as u64) as i16;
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

fn parse_webm(data: &[u8]) -> Result<ParsedWebm, MuxError> {
    let mut ebml_header = Vec::new();
    let mut info_body = Vec::new();
    let mut track_entries = Vec::new();
    let mut clusters = Vec::new();

    let mut pos = 0;
    while pos < data.len() {
        let Some((id, size, hdr_len)) = read_element_header(data, pos) else {
            break;
        };
        let body_start = pos + hdr_len;
        let body_end = match size {
            Some(s) => body_start.saturating_add(s as usize).min(data.len()),
            None => data.len(),
        };
        let body = &data[body_start..body_end];
        match id {
            ID_EBML => ebml_header = body.to_vec(),
            ID_SEGMENT => {
                parse_segment(body, &mut info_body, &mut track_entries, &mut clusters);
            }
            _ => {}
        }
        pos = body_end;
    }

    Ok(ParsedWebm {
        ebml_header,
        info_body,
        track_entries,
        clusters,
    })
}

fn parse_segment(
    seg: &[u8],
    info_body: &mut Vec<u8>,
    track_entries: &mut Vec<Vec<u8>>,
    clusters: &mut Vec<(u64, Vec<(u64, Vec<u8>)>)>,
) {
    let mut pos = 0;
    while pos < seg.len() {
        let Some((id, size, hdr_len)) = read_element_header(seg, pos) else {
            break;
        };
        let body_start = pos + hdr_len;
        let body_end = match size {
            Some(s) => body_start.saturating_add(s as usize).min(seg.len()),
            None => seg.len(),
        };
        let body = &seg[body_start..body_end];
        match id {
            ID_INFO => *info_body = body.to_vec(),
            ID_TRACKS => {
                let mut tpos = 0;
                while tpos < body.len() {
                    let Some((tid, tsize, thdr)) = read_element_header(body, tpos) else {
                        break;
                    };
                    let ts = tpos + thdr;
                    let te = match tsize {
                        Some(s) => ts.saturating_add(s as usize).min(body.len()),
                        None => body.len(),
                    };
                    if tid == ID_TRACK_ENTRY {
                        track_entries.push(body[ts..te].to_vec());
                    }
                    tpos = te;
                }
            }
            ID_CLUSTER => {
                let mut cluster_tc = 0u64;
                let mut blocks = Vec::new();
                let mut cpos = 0;
                while cpos < body.len() {
                    let Some((cid, csize, chdr)) = read_element_header(body, cpos) else {
                        break;
                    };
                    let cs = cpos + chdr;
                    let ce = match csize {
                        Some(s) => cs.saturating_add(s as usize).min(body.len()),
                        None => body.len(),
                    };
                    let cbody = &body[cs..ce];
                    match cid {
                        ID_TIMECODE => cluster_tc = decode_uint(cbody),
                        ID_SIMPLE_BLOCK if cbody.len() >= 4 => {
                            let (_, vlen) = read_vint(cbody, 0, true).unwrap_or((1, 1));
                            if cbody.len() >= vlen + 3 {
                                let rel = i16::from_be_bytes([cbody[vlen], cbody[vlen + 1]]);
                                let rel_u = rel.max(0) as u64;
                                blocks.push((rel_u, cbody.to_vec()));
                            }
                        }
                        _ => {}
                    }
                    cpos = ce;
                }
                clusters.push((cluster_tc, blocks));
            }
            _ => {}
        }
        pos = body_end;
    }
}

fn rewrite_track_number(entry: &[u8], track_no: u8) -> Vec<u8> {
    let mut out = Vec::with_capacity(entry.len() + 4);
    let mut pos = 0;
    let mut replaced = false;
    while pos < entry.len() {
        let Some((id, size, hdr)) = read_element_header(entry, pos) else {
            break;
        };
        let bs = pos + hdr;
        let be = match size {
            Some(s) => bs.saturating_add(s as usize).min(entry.len()),
            None => entry.len(),
        };
        if id == ID_TRACK_NUMBER {
            let _ = write_element(&mut out, ID_TRACK_NUMBER, &[track_no]);
            replaced = true;
        } else {
            out.extend_from_slice(&entry[pos..be]);
        }
        pos = be;
    }
    if !replaced {
        let _ = write_element(&mut out, ID_TRACK_NUMBER, &[track_no]);
    }
    out
}

fn rewrite_simple_block(block: &mut Vec<u8>, track_no: u8, rel_tc: i16) {
    let Some((_, vlen)) = read_vint(block, 0, true) else {
        return;
    };
    if block.len() < vlen + 3 {
        return;
    }
    let flags = block[vlen + 2];
    let payload = block[vlen + 3..].to_vec();
    block.clear();
    block.push(0x80 | track_no);
    block.extend_from_slice(&rel_tc.to_be_bytes());
    block.push(flags);
    block.extend_from_slice(&payload);
}

fn read_element_header(data: &[u8], pos: usize) -> Option<(u32, Option<u64>, usize)> {
    let (id, id_len) = read_vint(data, pos, false)?;
    let (size_val, size_len) = read_vint(data, pos + id_len, true)?;
    let unknown_mask = (1u64 << (7 * size_len)) - 1;
    let size = if size_val == unknown_mask {
        None
    } else {
        Some(size_val)
    };
    Some((id as u32, size, id_len + size_len))
}

fn read_vint(data: &[u8], pos: usize, strip_marker: bool) -> Option<(u64, usize)> {
    let first = *data.get(pos)?;
    if first == 0 {
        return None;
    }
    let len = first.leading_zeros() as usize + 1;
    if len > 8 || pos + len > data.len() {
        return None;
    }
    let mut val = if strip_marker {
        (first & ((1u8 << (8 - len)) - 1)) as u64
    } else {
        first as u64
    };
    for i in 1..len {
        val = (val << 8) | data[pos + i] as u64;
    }
    Some((val, len))
}

fn write_element(out: &mut impl Write, id: u32, body: &[u8]) -> std::io::Result<()> {
    let id_bytes = id.to_be_bytes();
    let start = id_bytes.iter().position(|&b| b != 0).unwrap_or(3);
    out.write_all(&id_bytes[start..])?;
    write_vint_size(out, body.len() as u64)?;
    out.write_all(body)
}

fn write_vint_size(out: &mut impl Write, size: u64) -> std::io::Result<()> {
    let len = if size < (1 << 7) - 1 {
        1
    } else if size < (1 << 14) - 1 {
        2
    } else if size < (1 << 21) - 1 {
        3
    } else if size < (1 << 28) - 1 {
        4
    } else {
        8
    };
    let mut buf = vec![0u8; len];
    let mut v = size;
    for i in (0..len).rev() {
        buf[i] = (v & 0xFF) as u8;
        v >>= 8;
    }
    buf[0] |= 1u8 << (8 - len);
    out.write_all(&buf)
}

fn decode_uint(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0u64, |acc, &b| (acc << 8) | b as u64)
}

fn encode_uint(val: u64) -> Vec<u8> {
    if val == 0 {
        return vec![0];
    }
    let b = val.to_be_bytes();
    let start = b.iter().position(|&x| x != 0).unwrap_or(7);
    b[start..].to_vec()
}
