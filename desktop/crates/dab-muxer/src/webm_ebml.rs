use crate::MuxError;
use std::io::Write;

pub(crate) const ID_EBML: u32 = 0x1A45_DFA3;
pub(crate) const ID_SEGMENT: u32 = 0x1853_8067;
pub(crate) const ID_INFO: u32 = 0x1549_A966;
pub(crate) const ID_TRACKS: u32 = 0x1654_AE6B;
pub(crate) const ID_TRACK_ENTRY: u32 = 0xAE;
pub(crate) const ID_TRACK_NUMBER: u32 = 0xD7;
const ID_TIMECODE_SCALE: u32 = 0x2A_D7B1;
pub(crate) const ID_CLUSTER: u32 = 0x1F43_B675;
pub(crate) const ID_TIMECODE: u32 = 0xE7;
const ID_BLOCK_GROUP: u32 = 0xA0;
const ID_BLOCK: u32 = 0xA1;
pub(crate) const ID_SIMPLE_BLOCK: u32 = 0xA3;

pub(crate) struct ParsedWebm {
    pub ebml_header: Vec<u8>,
    pub info_body: Vec<u8>,
    pub timecode_scale: u64,
    pub track_entries: Vec<Vec<u8>>,
    pub clusters: Vec<(u64, Vec<(u64, Vec<u8>)>)>,
}

pub(crate) fn parse_webm(data: &[u8]) -> Result<ParsedWebm, MuxError> {
    let (mut ebml_header, mut info_body) = (Vec::new(), Vec::new());
    let (mut track_entries, mut clusters) = (Vec::new(), Vec::new());
    let mut pos = 0;
    while pos < data.len() {
        let Some((id, size, hdr_len)) = read_element_header(data, pos) else {
            break;
        };
        let bs = pos + hdr_len;
        let be = size.map_or(data.len(), |s| bs.saturating_add(s as usize).min(data.len()));
        match id {
            ID_EBML => ebml_header = data[bs..be].to_vec(),
            ID_SEGMENT => parse_segment(&data[bs..be], &mut info_body, &mut track_entries, &mut clusters),
            _ => {}
        }
        pos = be;
    }
    let timecode_scale = read_timecode_scale(&info_body);
    Ok(ParsedWebm { ebml_header, info_body, timecode_scale, track_entries, clusters })
}

fn read_timecode_scale(info_body: &[u8]) -> u64 {
    let mut pos = 0;
    while pos < info_body.len() {
        let Some((id, size, hdr)) = read_element_header(info_body, pos) else {
            break;
        };
        let bs = pos + hdr;
        let be = size.map_or(info_body.len(), |s| bs.saturating_add(s as usize).min(info_body.len()));
        if id == ID_TIMECODE_SCALE {
            let scale = decode_uint(&info_body[bs..be]);
            if scale > 0 {
                return scale;
            }
        }
        pos = be;
    }
    1_000_000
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
        let bs = pos + hdr_len;
        let be = size.map_or(seg.len(), |s| bs.saturating_add(s as usize).min(seg.len()));
        let body = &seg[bs..be];
        match id {
            ID_INFO => *info_body = body.to_vec(),
            ID_TRACKS => parse_tracks(body, track_entries),
            ID_CLUSTER => clusters.push(parse_cluster(body)),
            _ => {}
        }
        pos = be;
    }
}

fn parse_tracks(body: &[u8], track_entries: &mut Vec<Vec<u8>>) {
    let mut pos = 0;
    while pos < body.len() {
        let Some((id, size, hdr)) = read_element_header(body, pos) else {
            break;
        };
        let bs = pos + hdr;
        let be = size.map_or(body.len(), |s| bs.saturating_add(s as usize).min(body.len()));
        if id == ID_TRACK_ENTRY {
            track_entries.push(body[bs..be].to_vec());
        }
        pos = be;
    }
}

fn parse_cluster(body: &[u8]) -> (u64, Vec<(u64, Vec<u8>)>) {
    let mut cluster_tc = 0u64;
    let mut blocks = Vec::new();
    let mut pos = 0;
    while pos < body.len() {
        let Some((id, size, hdr)) = read_element_header(body, pos) else {
            break;
        };
        let bs = pos + hdr;
        let be = size.map_or(body.len(), |s| bs.saturating_add(s as usize).min(body.len()));
        let cbody = &body[bs..be];
        match id {
            ID_TIMECODE => cluster_tc = decode_uint(cbody),
            ID_SIMPLE_BLOCK => push_block(cbody, &mut blocks),
            ID_BLOCK_GROUP => {
                let mut gpos = 0;
                while gpos < cbody.len() {
                    let Some((gid, gsize, ghdr)) = read_element_header(cbody, gpos) else {
                        break;
                    };
                    let gs = gpos + ghdr;
                    let ge = gsize.map_or(cbody.len(), |s| gs.saturating_add(s as usize).min(cbody.len()));
                    if gid == ID_BLOCK {
                        push_block(&cbody[gs..ge], &mut blocks);
                    }
                    gpos = ge;
                }
            }
            _ => {}
        }
        pos = be;
    }
    (cluster_tc, blocks)
}

fn push_block(data: &[u8], out: &mut Vec<(u64, Vec<u8>)>) {
    if data.len() < 4 {
        return;
    }
    let (_, vlen) = read_vint(data, 0, true).unwrap_or((1, 1));
    if data.len() >= vlen + 3 {
        let rel = i16::from_be_bytes([data[vlen], data[vlen + 1]]);
        out.push((rel.max(0) as u64, data.to_vec()));
    }
}

pub(crate) fn rewrite_track_number(entry: &[u8], track_no: u8) -> Vec<u8> {
    let mut out = Vec::with_capacity(entry.len() + 4);
    let mut pos = 0;
    let mut replaced = false;
    while pos < entry.len() {
        let Some((id, size, hdr)) = read_element_header(entry, pos) else {
            break;
        };
        let bs = pos + hdr;
        let be = size.map_or(entry.len(), |s| bs.saturating_add(s as usize).min(entry.len()));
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

pub(crate) fn rewrite_simple_block(block: &mut Vec<u8>, track_no: u8, rel_tc: i16) {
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
    let size = (size_val != unknown_mask).then_some(size_val);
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

pub(crate) fn write_element(out: &mut impl Write, id: u32, body: &[u8]) -> std::io::Result<()> {
    let id_bytes = id.to_be_bytes();
    let start = id_bytes.iter().position(|&b| b != 0).unwrap_or(3);
    out.write_all(&id_bytes[start..])?;
    let size = body.len() as u64;
    let len = if size < (1 << 7) - 1 { 1 } else if size < (1 << 14) - 1 { 2 } else if size < (1 << 21) - 1 { 3 } else if size < (1 << 28) - 1 { 4 } else { 8 };
    let mut buf = vec![0u8; len];
    let mut v = size;
    for i in (0..len).rev() {
        buf[i] = (v & 0xFF) as u8;
        v >>= 8;
    }
    buf[0] |= 1u8 << (8 - len);
    out.write_all(&buf)?;
    out.write_all(body)
}

fn decode_uint(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0u64, |acc, &b| (acc << 8) | b as u64)
}

pub(crate) fn encode_uint(val: u64) -> Vec<u8> {
    if val == 0 {
        return vec![0];
    }
    let b = val.to_be_bytes();
    let start = b.iter().position(|&x| x != 0).unwrap_or(7);
    b[start..].to_vec()
}
