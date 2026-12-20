#![cfg(feature = "etl")]

use nmea_0183_rs::nmea::Etl;
use nmea_0183_rs::{NmeaSentence, parse_frame, parse_frame_into};

// Synthetic fixture based on IEC 61162-1:2024, §8.3.34.
const FIXTURE: &str = "$ETETL,120102.25,O,01,20,P,2*4B";

#[test]
fn dispatch() {
    let frame = parse_frame(FIXTURE).expect("valid fixture checksum");
    let expected = NmeaSentence::Etl(Etl::parse(&frame.fields));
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
        .to_sentence_into("ET", &mut encoded)
        .expect("encode ETL");
    assert_eq!(encoded.trim_end(), FIXTURE);
    let frame = parse_frame(&encoded).expect("decode encoded ETL");
    assert_eq!(NmeaSentence::parse(&frame), original);
}

#[test]
fn roundtrip() {
    let original = NmeaSentence::Etl(Etl {
        telegraph_position: Some(1),
        ..Etl::default()
    });
    let encoded = original.to_sentence("ET").expect("encode ETL");
    let frame = parse_frame(&encoded).expect("decode encoded ETL");
    assert_eq!(frame.fields[2], "01");
    assert_eq!(NmeaSentence::parse(&frame), original);
}
