#![cfg(feature = "hss")]

use nmea_0183_rs::nmea::Hss;
use nmea_0183_rs::{NmeaSentence, parse_frame, parse_frame_into};

// Synthetic fixture based on IEC 61162-1:2024 §8.3.57.
const FIXTURE: &str = "$IIHSS,PORT1,-25.75,A*0B";

fn expected() -> Hss {
    Hss {
        measurement_point_id: Some("PORT1".into()),
        measurement: Some(-25.75),
        status: Some('A'),
    }
}

#[test]
fn decode_encode() {
    let frame = parse_frame(FIXTURE).expect("fixture checksum");
    let decoded = NmeaSentence::parse(&frame);
    let mut out = String::with_capacity(82);
    out.push_str("previous sentence");
    decoded
        .to_sentence_into("II", &mut out)
        .expect("encode into buffer");
    assert_eq!(out.strip_suffix("\r\n"), Some(FIXTURE));
    let frame = parse_frame(&out).expect("encoded frame checksum");
    assert_eq!(NmeaSentence::parse(&frame), decoded);
}

#[test]
fn dispatch() {
    let expected = NmeaSentence::Hss(expected());
    let frame = parse_frame(FIXTURE).expect("fixture checksum");
    let mut fields = Vec::with_capacity(frame.fields.len());
    let borrowed = parse_frame_into(FIXTURE, &mut fields).expect("borrowed frame");
    assert_eq!(NmeaSentence::parse(&frame), expected);
    assert_eq!(NmeaSentence::parse_ref(borrowed), expected);
}

#[test]
fn roundtrip() {
    let original = NmeaSentence::Hss(expected());
    let encoded = original.to_sentence("II").expect("encode frame");
    let frame = parse_frame(&encoded).expect("encoded frame checksum");
    assert_eq!(NmeaSentence::parse(&frame), original);
}
