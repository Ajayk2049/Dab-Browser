use crate::MuxError;
use std::collections::HashMap;
use std::fs::File;
use std::io::{Read, Seek, SeekFrom};

#[derive(Clone, Copy, Debug, Default)]
struct TrexDefaults {
    default_sample_duration: u32,
    default_sample_size: u32,
    default_sample_flags: u32,
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct SampleMeta {
    pub offset: u64,
    pub size: u32,
    pub start_time: u64,
    pub duration: u32,
    pub rendering_offset: i32,
    pub is_sync: bool,
}

/// Parses ISO BMFF `moov/mvex/trex` and `moof/traf/{tfhd,tfdt,trun}` boxes to
/// recover exact sample offsets, sizes, durations, CTS offsets, and sync flags
/// for a fragmented MP4 track (works around `mp4 0.14` returning offset 0).
pub(crate) fn extract_fmp4_samples(
    file: &mut File,
    file_size: u64,
    target_track_id: u32,
    all_sync: bool,
) -> Result<Vec<SampleMeta>, MuxError> {
    let mut trex_map: HashMap<u32, TrexDefaults> = HashMap::new();
    let mut samples = Vec::new();
    let mut pts_cursor = 0u64;
    let mut pos = 0u64;

    while pos + 8 <= file_size {
        let (box_type, box_size, header_size) = read_box_header(file, pos, file_size)?;
        let body_start = pos + header_size;
        let box_end = pos + box_size;

        match &box_type {
            b"moov" => parse_moov_trex(file, body_start, box_end, &mut trex_map)?,
            b"moof" => parse_moof(
                file,
                pos,
                body_start,
                box_end,
                target_track_id,
                all_sync,
                &trex_map,
                &mut pts_cursor,
                &mut samples,
            )?,
            _ => {}
        }
        if box_end <= pos {
            break;
        }
        pos = box_end;
    }
    Ok(samples)
}

fn parse_moov_trex(
    file: &mut File,
    start: u64,
    end: u64,
    trex_map: &mut HashMap<u32, TrexDefaults>,
) -> Result<(), MuxError> {
    let mut pos = start;
    while pos + 8 <= end {
        let (box_type, box_size, header_size) = read_box_header(file, pos, end)?;
        let (body_start, box_end) = (pos + header_size, pos + box_size);
        if &box_type == b"mvex" {
            let mut mpos = body_start;
            while mpos + 8 <= box_end {
                let (mtype, msize, mhdr) = read_box_header(file, mpos, box_end)?;
                let (mbody, mend) = (mpos + mhdr, mpos + msize);
                if &mtype == b"trex" && mend - mbody >= 24 {
                    let buf = read_bytes(file, mbody, 24)?;
                    let track_id = u32::from_be_bytes(buf[4..8].try_into().unwrap());
                    trex_map.insert(
                        track_id,
                        TrexDefaults {
                            default_sample_duration: u32::from_be_bytes(buf[12..16].try_into().unwrap()),
                            default_sample_size: u32::from_be_bytes(buf[16..20].try_into().unwrap()),
                            default_sample_flags: u32::from_be_bytes(buf[20..24].try_into().unwrap()),
                        },
                    );
                }
                if mend <= mpos {
                    break;
                }
                mpos = mend;
            }
        }
        if box_end <= pos {
            break;
        }
        pos = box_end;
    }
    Ok(())
}

#[allow(clippy::too_many_arguments)]
fn parse_moof(
    file: &mut File,
    moof_offset: u64,
    start: u64,
    end: u64,
    target_track_id: u32,
    all_sync: bool,
    trex_map: &HashMap<u32, TrexDefaults>,
    pts_cursor: &mut u64,
    out: &mut Vec<SampleMeta>,
) -> Result<(), MuxError> {
    let mut pos = start;
    while pos + 8 <= end {
        let (box_type, box_size, header_size) = read_box_header(file, pos, end)?;
        let (body_start, box_end) = (pos + header_size, pos + box_size);
        if &box_type == b"traf" {
            parse_traf(
                file,
                moof_offset,
                body_start,
                box_end,
                target_track_id,
                all_sync,
                trex_map,
                pts_cursor,
                out,
            )?;
        }
        if box_end <= pos {
            break;
        }
        pos = box_end;
    }
    Ok(())
}

#[allow(clippy::too_many_arguments)]
fn parse_traf(
    file: &mut File,
    moof_offset: u64,
    start: u64,
    end: u64,
    target_track_id: u32,
    all_sync: bool,
    trex_map: &HashMap<u32, TrexDefaults>,
    pts_cursor: &mut u64,
    out: &mut Vec<SampleMeta>,
) -> Result<(), MuxError> {
    let mut track_id = 0u32;
    let mut base_data_offset: Option<u64> = None;
    let mut def_dur: Option<u32> = None;
    let mut def_size: Option<u32> = None;
    let mut def_flags: Option<u32> = None;
    let mut tfdt_base_time: Option<u64> = None;
    let mut truns = Vec::new();

    let mut pos = start;
    while pos + 8 <= end {
        let (ttype, tsize, thdr) = read_box_header(file, pos, end)?;
        let (tbody, tend) = (pos + thdr, pos + tsize);
        match &ttype {
            b"tfhd" => {
                let buf = read_bytes(file, tbody, (tend - tbody) as usize)?;
                if buf.len() >= 8 {
                    let flags = u32::from_be_bytes([0, buf[1], buf[2], buf[3]]);
                    track_id = u32::from_be_bytes(buf[4..8].try_into().unwrap());
                    let mut c = 8;
                    if flags & 0x01 != 0 && c + 8 <= buf.len() {
                        base_data_offset = Some(u64::from_be_bytes(buf[c..c + 8].try_into().unwrap()));
                        c += 8;
                    }
                    if flags & 0x02 != 0 && c + 4 <= buf.len() {
                        c += 4;
                    }
                    if flags & 0x08 != 0 && c + 4 <= buf.len() {
                        def_dur = Some(u32::from_be_bytes(buf[c..c + 4].try_into().unwrap()));
                        c += 4;
                    }
                    if flags & 0x10 != 0 && c + 4 <= buf.len() {
                        def_size = Some(u32::from_be_bytes(buf[c..c + 4].try_into().unwrap()));
                        c += 4;
                    }
                    if flags & 0x20 != 0 && c + 4 <= buf.len() {
                        def_flags = Some(u32::from_be_bytes(buf[c..c + 4].try_into().unwrap()));
                    }
                }
            }
            b"tfdt" => {
                let buf = read_bytes(file, tbody, (tend - tbody) as usize)?;
                if buf.len() >= 8 && buf[0] == 0 {
                    tfdt_base_time = Some(u32::from_be_bytes(buf[4..8].try_into().unwrap()) as u64);
                } else if buf.len() >= 12 && buf[0] == 1 {
                    tfdt_base_time = Some(u64::from_be_bytes(buf[4..12].try_into().unwrap()));
                }
            }
            b"trun" => truns.push((tbody, tend)),
            _ => {}
        }
        if tend <= pos {
            break;
        }
        pos = tend;
    }

    if track_id != target_track_id {
        return Ok(());
    }
    let trex = trex_map.get(&track_id).copied().unwrap_or_default();
    let defaults = TrexDefaults {
        default_sample_duration: def_dur.unwrap_or(trex.default_sample_duration),
        default_sample_size: def_size.unwrap_or(trex.default_sample_size),
        default_sample_flags: def_flags.unwrap_or(trex.default_sample_flags),
    };
    let anchor = base_data_offset.unwrap_or(moof_offset);
    if let Some(base_t) = tfdt_base_time {
        *pts_cursor = base_t;
    }

    let mut implicit_offset = anchor;
    for (trun_start, trun_end) in truns {
        let buf = read_bytes(file, trun_start, (trun_end - trun_start) as usize)?;
        implicit_offset = parse_trun(&buf, anchor, implicit_offset, defaults, all_sync, pts_cursor, out);
    }
    Ok(())
}

fn parse_trun(
    buf: &[u8],
    anchor: u64,
    implicit_offset: u64,
    defaults: TrexDefaults,
    all_sync: bool,
    pts_cursor: &mut u64,
    out: &mut Vec<SampleMeta>,
) -> u64 {
    if buf.len() < 8 {
        return implicit_offset;
    }
    let (version, flags) = (buf[0], u32::from_be_bytes([0, buf[1], buf[2], buf[3]]));
    let sample_count = u32::from_be_bytes(buf[4..8].try_into().unwrap());
    let mut c = 8;
    let mut offset = if flags & 0x01 != 0 && c + 4 <= buf.len() {
        let rel = i32::from_be_bytes(buf[c..c + 4].try_into().unwrap()) as i128;
        c += 4;
        (anchor as i128 + rel).max(0) as u64
    } else {
        implicit_offset
    };
    let first_flags = if flags & 0x04 != 0 && c + 4 <= buf.len() {
        let f = u32::from_be_bytes(buf[c..c + 4].try_into().unwrap());
        c += 4;
        Some(f)
    } else {
        None
    };

    for i in 0..sample_count {
        let read_u32 = |c: &mut usize| -> Option<u32> {
            (*c + 4 <= buf.len()).then(|| {
                let v = u32::from_be_bytes(buf[*c..*c + 4].try_into().unwrap());
                *c += 4;
                v
            })
        };
        let duration = if flags & 0x0100 != 0 { read_u32(&mut c) } else { None }
            .unwrap_or(defaults.default_sample_duration);
        let size = if flags & 0x0200 != 0 { read_u32(&mut c) } else { None }
            .unwrap_or(defaults.default_sample_size);
        let sflags = if flags & 0x0400 != 0 { read_u32(&mut c) } else { None }
            .unwrap_or_else(|| if i == 0 { first_flags.unwrap_or(defaults.default_sample_flags) } else { defaults.default_sample_flags });
        let rendering_offset = if flags & 0x0800 != 0 {
            read_u32(&mut c).map(|raw| if version == 0 { raw as i32 } else { i32::from_be_bytes(raw.to_be_bytes()) }).unwrap_or(0)
        } else {
            0
        };
        let is_sync = all_sync || ((sflags >> 16) & 0x01) == 0;
        out.push(SampleMeta { offset, size, start_time: *pts_cursor, duration, rendering_offset, is_sync });
        offset = offset.saturating_add(size as u64);
        *pts_cursor = pts_cursor.saturating_add(duration as u64);
    }
    offset
}

fn read_bytes(file: &mut File, pos: u64, len: usize) -> Result<Vec<u8>, MuxError> {
    let mut buf = vec![0u8; len];
    file.seek(SeekFrom::Start(pos))?;
    file.read_exact(&mut buf)?;
    Ok(buf)
}

fn read_box_header(file: &mut File, pos: u64, limit: u64) -> Result<([u8; 4], u64, u64), MuxError> {
    let mut hdr = [0u8; 8];
    file.seek(SeekFrom::Start(pos))?;
    file.read_exact(&mut hdr)?;
    let size32 = u32::from_be_bytes(hdr[0..4].try_into().unwrap()) as u64;
    let box_type = [hdr[4], hdr[5], hdr[6], hdr[7]];
    match size32 {
        0 => Ok((box_type, limit.saturating_sub(pos), 8)),
        1 if pos + 16 <= limit => {
            let mut ext = [0u8; 8];
            file.read_exact(&mut ext)?;
            Ok((box_type, u64::from_be_bytes(ext), 16))
        }
        1 => Err(MuxError::Container("truncated largesize box".into())),
        n => Ok((box_type, n, 8)),
    }
}
