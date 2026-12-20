#![cfg(feature = "gen")]

use nmea_0183_rs::nmea::Gen;
use nmea_0183_rs::{NmeaSentence, parse_frame, parse_frame_into};

// Published example from IEC 61162-1:2024, §8.3.40.
const FIXTURE: &str = "$VRGEN,0000,011200.00,0123,4567,89AB,CDEF,0123,4567,89AB,CDEF*64";

#[test]
fn dispatch() {
    let frame = parse_frame(FIXTURE).expect("valid fixture checksum");
    let expected = NmeaSentence::Gen(Gen::parse(&frame.fields));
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
        .to_sentence_into("VR", &mut encoded)
        .expect("encode GEN");
    assert_eq!(encoded.trim_end(), FIXTURE);
    let frame = parse_frame(&encoded).expect("decode encoded GEN");
    assert_eq!(NmeaSentence::parse(&frame), original);
}

#[test]
fn roundtrip() {
    let original = NmeaSentence::Gen(Gen {
        data: vec!["0123".into(), String::new(), "4567".into()],
        ..Gen::default()
    });
    let encoded = original.to_sentence("VR").expect("encode GEN");
    let frame = parse_frame(&encoded).expect("decode encoded GEN");
    assert_eq!(frame.fields, ["", "", "0123", "", "4567"]);
    assert_eq!(NmeaSentence::parse(&frame), original);
}
