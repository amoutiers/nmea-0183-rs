#![cfg(feature = "epv")]

use nmea_0183_rs::nmea::sentences::Epv;
use nmea_0183_rs::{NmeaSentence, parse_frame};

// Published response from IEC 61162-1:2024, §8.3.33, example 1.
const FIXTURE: &str = "$AIEPV,R,AI,503123450,101,38400*05";

#[test]
fn dispatch() {
    let frame = parse_frame(FIXTURE).expect("valid fixture checksum");
    assert_eq!(
        NmeaSentence::parse(&frame),
        NmeaSentence::Epv(Epv::parse(&frame.fields))
    );
}

#[test]
fn decode_encode() {
    let frame = parse_frame(FIXTURE).expect("valid fixture checksum");
    let original = NmeaSentence::parse(&frame);
    let encoded = original.to_sentence("AI").expect("encode EPV");
    assert_eq!(encoded.trim_end(), FIXTURE);
    let frame = parse_frame(&encoded).expect("decode encoded EPV");
    assert_eq!(NmeaSentence::parse(&frame), original);
}

#[test]
fn roundtrip() {
    let original = NmeaSentence::Epv(Epv {
        property_id: Some(101),
        ..Epv::default()
    });
    let encoded = original.to_sentence("AI").expect("encode EPV");
    let frame = parse_frame(&encoded).expect("decode encoded EPV");
    assert_eq!(NmeaSentence::parse(&frame), original);
}
