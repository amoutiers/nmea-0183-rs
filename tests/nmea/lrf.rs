#![cfg(feature = "lrf")]

use nmea_0183_rs::nmea::Lrf;
use nmea_0183_rs::{NmeaSentence, parse_frame, parse_frame_into};

// Synthetic fixture based on IEC 61162-1:2024 §8.3.62.
const FIXTURE: &str = "$AILRF,6,003123456,TEST SHIP,ABCEF,22342*3C";

fn expected() -> Lrf {
    Lrf {
        sequence: Some(6),
        requestor_mmsi: Some("003123456".into()),
        requestor_name: Some("TEST SHIP".into()),
        requested_functions: Some("ABCEF".into()),
        reply_status: Some("22342".into()),
    }
}

#[test]
fn dispatch() {
    let expected = NmeaSentence::Lrf(expected());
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
    let original = NmeaSentence::Lrf(expected());
    let encoded = original.to_sentence("AI").expect("encode");
    let frame = parse_frame(&encoded).expect("encoded frame checksum");
    assert_eq!(NmeaSentence::parse(&frame), original);
}
