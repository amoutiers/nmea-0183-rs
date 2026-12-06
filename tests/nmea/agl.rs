#![cfg(feature = "agl")]

use nmea_0183_rs::nmea::sentences::Agl;
use nmea_0183_rs::{NmeaSentence, parse_frame};

// Synthetic fixture based on IEC 61162-1:2024, §8.3.9.
const FIXTURE: &str = "$IIAGL,01,01,08,BAM1,ABC,1001,0,,DEF,2002,3*15";

#[test]
fn dispatch() {
    let frame = parse_frame(FIXTURE).expect("fixture checksum");
    assert_eq!(
        NmeaSentence::parse(&frame),
        NmeaSentence::Agl(Agl::parse(&frame.fields))
    );
}

#[test]
fn decode_encode() {
    let frame = parse_frame(FIXTURE).expect("fixture checksum");
    let original = NmeaSentence::parse(&frame);
    let encoded = original.to_sentence("II").expect("encode AGL");
    let frame = parse_frame(&encoded).expect("decode encoded AGL");
    assert_eq!(NmeaSentence::parse(&frame), original);
}

#[test]
fn roundtrip() {
    let original = NmeaSentence::Agl(Agl {
        message_id: Some(9),
        ..Agl::default()
    });
    let encoded = original.to_sentence("II").expect("encode AGL");
    let frame = parse_frame(&encoded).expect("decode encoded AGL");
    assert_eq!(NmeaSentence::parse(&frame), original);
}
