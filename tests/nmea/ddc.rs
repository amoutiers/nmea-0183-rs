#![cfg(feature = "ddc")]

use nmea_0183_rs::nmea::sentences::Ddc;
use nmea_0183_rs::{NmeaSentence, parse_frame};

// Published example from IEC PAS 61162-103:2021, §2.2.1, example 2.
const FIXTURE: &str = "$IIDDC,D,75,D,C,P*7E";

#[test]
fn dispatch() {
    let frame = parse_frame(FIXTURE).expect("valid fixture checksum");
    assert_eq!(
        NmeaSentence::parse(&frame),
        NmeaSentence::Ddc(Ddc::parse(&frame.fields))
    );
}

#[test]
fn decode_encode() {
    let frame = parse_frame(FIXTURE).expect("valid fixture checksum");
    let original = NmeaSentence::parse(&frame);
    let encoded = original.to_sentence("II").expect("encode DDC");
    assert_eq!(encoded.trim_end(), FIXTURE);
    let frame = parse_frame(&encoded).expect("decode encoded DDC");
    assert_eq!(NmeaSentence::parse(&frame), original);
}

#[test]
fn roundtrip() {
    let original = NmeaSentence::Ddc(Ddc {
        brightness: Some(5),
        ..Ddc::default()
    });
    let encoded = original.to_sentence("II").expect("encode DDC");
    let frame = parse_frame(&encoded).expect("decode encoded DDC");
    assert_eq!(NmeaSentence::parse(&frame), original);
}
