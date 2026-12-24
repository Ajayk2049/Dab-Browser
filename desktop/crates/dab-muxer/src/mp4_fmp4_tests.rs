use crate::mp4_fmp4::extract_fmp4_samples;
use std::fs::File;
use std::io::Write;

fn make_box(fourcc: &[u8; 4], payload: &[u8]) -> Vec<u8> {
    let len = (8 + payload.len()) as u32;
    let mut out = Vec::with_capacity(len as usize);
    out.extend_from_slice(&len.to_be_bytes());
    out.extend_from_slice(fourcc);
    out.extend_from_slice(payload);
    out
}

#[test]
fn fmp4_extractor_computes_exact_offsets_and_timestamps() {
    let mut trex_payload = vec![0u8; 24];
    trex_payload[4..8].copy_from_slice(&1u32.to_be_bytes());
    trex_payload[12..16].copy_from_slice(&512u32.to_be_bytes());
    trex_payload[20..24].copy_from_slice(&0x0101_0000u32.to_be_bytes());
    let moov = make_box(b"moov", &make_box(b"mvex", &make_box(b"trex", &trex_payload)));

    let mut tfhd_payload = vec![0u8; 8];
    tfhd_payload[1..4].copy_from_slice(&[0x02, 0x00, 0x00]);
    tfhd_payload[4..8].copy_from_slice(&1u32.to_be_bytes());
    let tfhd = make_box(b"tfhd", &tfhd_payload);

    let mut tfdt_payload = vec![0u8; 12];
    tfdt_payload[0] = 1;
    tfdt_payload[4..12].copy_from_slice(&1024u64.to_be_bytes());
    let tfdt = make_box(b"tfdt", &tfdt_payload);

    let mut trun_payload = Vec::new();
    trun_payload.extend_from_slice(&0x0000_0A05u32.to_be_bytes());
    trun_payload.extend_from_slice(&2u32.to_be_bytes());
    let data_offset_pos = trun_payload.len();
    trun_payload.extend_from_slice(&0i32.to_be_bytes());
    trun_payload.extend_from_slice(&0x0200_0000u32.to_be_bytes());
    trun_payload.extend_from_slice(&4u32.to_be_bytes());
    trun_payload.extend_from_slice(&256u32.to_be_bytes());
    trun_payload.extend_from_slice(&3u32.to_be_bytes());
    trun_payload.extend_from_slice(&0u32.to_be_bytes());

    let moof_len = 8 + 8 + tfhd.len() + tfdt.len() + 8 + trun_payload.len();
    let data_offset = (moof_len + 8) as i32;
    trun_payload[data_offset_pos..data_offset_pos + 4].copy_from_slice(&data_offset.to_be_bytes());

    let mut traf_body = Vec::new();
    traf_body.extend_from_slice(&tfhd);
    traf_body.extend_from_slice(&tfdt);
    traf_body.extend_from_slice(&make_box(b"trun", &trun_payload));
    let moof = make_box(b"moof", &make_box(b"traf", &traf_body));
    let mdat = make_box(b"mdat", b"ABCDxyz");

    let mut blob = Vec::new();
    blob.extend_from_slice(&moov);
    let moof_pos = blob.len() as u64;
    blob.extend_from_slice(&moof);
    blob.extend_from_slice(&mdat);

    let tmp = std::env::temp_dir().join("dab_fmp4_test.mp4");
    File::create(&tmp).unwrap().write_all(&blob).unwrap();

    let mut rf = File::open(&tmp).unwrap();
    let len = rf.metadata().unwrap().len();
    let samples = extract_fmp4_samples(&mut rf, len, 1, false).unwrap();
    let _ = std::fs::remove_file(&tmp);

    assert_eq!(samples.len(), 2);
    assert_eq!(samples[0].offset, moof_pos + data_offset as u64);
    assert_eq!(samples[0].size, 4);
    assert_eq!(samples[0].start_time, 1024);
    assert_eq!(samples[0].duration, 512);
    assert_eq!(samples[0].rendering_offset, 256);
    assert!(samples[0].is_sync);
    assert_eq!(samples[1].offset, moof_pos + data_offset as u64 + 4);
    assert_eq!(samples[1].size, 3);
    assert_eq!(samples[1].start_time, 1536);
    assert_eq!(samples[1].duration, 512);
    assert_eq!(samples[1].rendering_offset, 0);
    assert!(!samples[1].is_sync);
}
