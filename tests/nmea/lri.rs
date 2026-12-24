#![cfg(feature = "lri")]

use nmea_0183_rs::nmea::Lri;
use nmea_0183_rs::{NmeaSentence, parse_frame, parse_frame_into};

// Synthetic fixture based on IEC 61162-1:2024 §8.3.63.
const FIXTURE: &str = "$AILRI,6,0,003123456,,5620.5,N,00410.5,E,5410.5,N,00110.5,W*7B";

fn expected() -> Lri {
    Lri {
        sequence: Some(6),
        control_flag: Some('0'),
        requestor_mmsi: Some("003123456".into()),
        destination_mmsi: None,
        northeast_latitude: Some(5620.5),
        northeast_north_south: Some('N'),
        northeast_longitude: Some(410.5),
        northeast_east_west: Some('E'),
        southwest_latitude: Some(5410.5),
        southwest_north_south: Some('N'),
        southwest_longitude: Some(110.5),
        southwest_east_west: Some('W'),
    }
}

#[test]
fn dispatch() {
    let expected = NmeaSentence::Lri(expected());
    let frame = parse_frame(FIXTURE).expect("fixture checksum");
    let mut fields = Vec::with_capacity(frame.fields.len());
    let borrowed = parse_frame_into(FIXTURE, &mut fields).expect("borrowed frame");
    assert_eq!(NmeaSentence::parse(&frame), expected);
    assert_eq!(NmeaSentence::parse_ref(borrowed), expected);
}

#[test]
fn decode_encode() {
    let frame = parse_frame(FIXTURE).expect("fixture checksum");
    let decoded = NmeaSentence::parse(&frame);
    let mut out = String::with_capacity(82);
    out.push_str("previous frame");
    decoded
        .to_sentence_into("AI", &mut out)
        .expect("encode into buffer");
    assert_eq!(out.trim_end(), FIXTURE);
    assert!(out.ends_with("\r\n"));
    let frame = parse_frame(&out).expect("encoded frame checksum");
    assert_eq!(NmeaSentence::parse(&frame), decoded);
}

#[test]
fn roundtrip() {
    let original = NmeaSentence::Lri(expected());
    let encoded = original.to_sentence("AI").expect("encode");
    let frame = parse_frame(&encoded).expect("encoded frame checksum");
    assert_eq!(NmeaSentence::parse(&frame), original);
}
