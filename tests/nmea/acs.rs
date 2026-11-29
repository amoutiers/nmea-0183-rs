#![cfg(feature = "acs")]

use nmea_0183_rs::nmea::sentences::Acs;
use nmea_0183_rs::{NmeaSentence, parse_frame};

// Ocean Signal ATB1 test report 75936859-01, channel management test.
const FIXTURE: &str = "$AIACS,3,4661000,142720.00,01,04,2019*7C";

#[test]
fn dispatch() {
    let frame = parse_frame(FIXTURE).expect("valid ACS frame");
    assert!(matches!(NmeaSentence::parse(&frame), NmeaSentence::Acs(_)));
}

#[test]
fn decode_encode() {
    let frame = parse_frame(FIXTURE).expect("valid ACS frame");
    let decoded = NmeaSentence::parse(&frame);
    let encoded = decoded.to_sentence("AI").expect("encode ACS");
    assert_eq!(encoded.trim_end(), FIXTURE);
    let reparsed = parse_frame(&encoded).expect("re-parse ACS");
    assert_eq!(NmeaSentence::parse(&reparsed), decoded);
}

#[test]
fn roundtrip() {
    let original = NmeaSentence::Acs(Acs {
        mmsi: Some("000006003".into()),
        ..Default::default()
    });
    let encoded = original.to_sentence("AI").expect("encode ACS");
    let frame = parse_frame(&encoded).expect("re-parse ACS");
    assert_eq!(NmeaSentence::parse(&frame), original);
}
