#![cfg(feature = "abk")]

use nmea_0183_rs::nmea::sentences::Abk;
use nmea_0183_rs::{NmeaSentence, parse_frame};

// Ocean Signal ATB1 IEC 61162-1 test report 75936860-03, ABK test.
const FIXTURE: &str = "$AIABK,200300900,A,6,2,0*21";

#[test]
fn dispatch() {
    let frame = parse_frame(FIXTURE).expect("valid ABK frame");
    assert!(matches!(NmeaSentence::parse(&frame), NmeaSentence::Abk(_)));
}

#[test]
fn decode_encode() {
    let frame = parse_frame(FIXTURE).expect("valid ABK frame");
    let decoded = NmeaSentence::parse(&frame);
    let encoded = decoded.to_sentence("AI").expect("encode ABK");
    assert_eq!(encoded.trim_end(), FIXTURE);
    let reparsed = parse_frame(&encoded).expect("re-parse ABK");
    assert_eq!(NmeaSentence::parse(&reparsed), decoded);
}

#[test]
fn roundtrip() {
    let original = NmeaSentence::Abk(Abk {
        ack_type: Some(3),
        ..Default::default()
    });
    let encoded = original.to_sentence("AI").expect("encode ABK");
    let frame = parse_frame(&encoded).expect("re-parse ABK");
    assert_eq!(NmeaSentence::parse(&frame), original);
}
