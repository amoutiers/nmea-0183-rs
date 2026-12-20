#![cfg(feature = "gdc")]

use nmea_0183_rs::nmea::Gdc;
use nmea_0183_rs::{NmeaSentence, parse_frame, parse_frame_into};

// Synthetic fixture based on IEC 61162-1:2024, §8.3.39.
const FIXTURE: &str = "$GPGDC,10,3,10,24,-12.75,133,345600,160.2,2.5,5*62";

#[test]
fn dispatch() {
    let frame = parse_frame(FIXTURE).expect("valid fixture checksum");
    let expected = NmeaSentence::Gdc(Gdc::parse(&frame.fields));
    assert_eq!(NmeaSentence::parse(&frame), expected);
    let mut fields = Vec::new();
    let borrowed = parse_frame_into(FIXTURE, &mut fields).expect("borrowed frame");
    assert_eq!(NmeaSentence::parse_ref(borrowed), expected);
}

#[test]
fn decode_encode() {
    let frame = parse_frame(FIXTURE).expect("valid fixture checksum");
    let original = NmeaSentence::parse(&frame);
    let mut encoded = String::from("previous contents");
    original
        .to_sentence_into("GP", &mut encoded)
        .expect("encode GDC");
    assert_eq!(encoded.trim_end(), FIXTURE);
    let frame = parse_frame(&encoded).expect("decode encoded GDC");
    assert_eq!(NmeaSentence::parse(&frame), original);
}

#[test]
fn roundtrip() {
    let original = NmeaSentence::Gdc(Gdc {
        satellite_id: Some(24),
        ..Gdc::default()
    });
    let encoded = original.to_sentence("GP").expect("encode GDC");
    let frame = parse_frame(&encoded).expect("decode encoded GDC");
    assert_eq!(NmeaSentence::parse(&frame), original);
}
