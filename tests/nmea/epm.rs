#![cfg(feature = "epm")]

use nmea_0183_rs::nmea::sentences::Epm;
use nmea_0183_rs::{NmeaSentence, parse_frame};

// Published example from IEC 61162-1:2024, §8.3.32.
const FIXTURE: &str =
    "$EIEPM,02,01,98,C,AI,503123450,1234,This-is-an-example-of-a-long-parameter*53";

#[test]
fn dispatch() {
    let frame = parse_frame(FIXTURE).expect("valid fixture checksum");
    assert_eq!(
        NmeaSentence::parse(&frame),
        NmeaSentence::Epm(Epm::parse(&frame.fields))
    );
}

#[test]
fn decode_encode() {
    let frame = parse_frame(FIXTURE).expect("valid fixture checksum");
    let original = NmeaSentence::parse(&frame);
    let encoded = original.to_sentence("EI").expect("encode EPM");
    assert_eq!(encoded.trim_end(), FIXTURE);
    let frame = parse_frame(&encoded).expect("decode encoded EPM");
    assert_eq!(NmeaSentence::parse(&frame), original);
}

#[test]
fn roundtrip() {
    let original = NmeaSentence::Epm(Epm {
        message_id: Some(7),
        ..Epm::default()
    });
    let encoded = original.to_sentence("EI").expect("encode EPM");
    let frame = parse_frame(&encoded).expect("decode encoded EPM");
    assert_eq!(NmeaSentence::parse(&frame), original);
}
