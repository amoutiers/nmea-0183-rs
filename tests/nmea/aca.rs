#![cfg(feature = "aca")]

use nmea_0183_rs::nmea::sentences::Aca;
use nmea_0183_rs::{NmeaSentence, parse_frame};

// JRC JHS-183 test report 75918046, p. 36.
const FIXTURE: &str =
    "$AIACA,8,5200.0,N,00200.0,W,5000.0,N,00300.0,W,1,2088,0,2060,0,0,1,B,1,103300.00*36";

#[test]
fn dispatch() {
    let frame = parse_frame(FIXTURE).expect("fixture checksum");
    assert_eq!(
        NmeaSentence::parse(&frame),
        NmeaSentence::Aca(Aca::parse(&frame.fields))
    );
}

#[test]
fn decode_encode() {
    let frame = parse_frame(FIXTURE).expect("fixture checksum");
    let original = NmeaSentence::parse(&frame);
    let encoded = original.to_sentence("AI").expect("encode ACA");
    let frame = parse_frame(&encoded).expect("decode encoded ACA");
    assert_eq!(NmeaSentence::parse(&frame), original);
}

#[test]
fn roundtrip() {
    let original = NmeaSentence::Aca(Aca {
        sequence: Some(3),
        ..Aca::default()
    });
    let encoded = original.to_sentence("AI").expect("encode ACA");
    let frame = parse_frame(&encoded).expect("decode encoded ACA");
    assert_eq!(NmeaSentence::parse(&frame), original);
}
