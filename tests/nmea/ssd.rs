#![cfg(feature = "ssd")]

use nmea_0183_rs::nmea::sentences::Ssd;
use nmea_0183_rs::{NmeaSentence, parse_frame};

// Ocean Signal ATB1 test report 75936859-01, ship static data test.
const FIXTURE: &str = "$AISSD,1234567,TUV TEST B,1,2,3,4,1,AI*42";

#[test]
fn dispatch() {
    let frame = parse_frame(FIXTURE).expect("valid SSD frame");
    assert!(matches!(NmeaSentence::parse(&frame), NmeaSentence::Ssd(_)));
}

#[test]
fn decode_encode() {
    let frame = parse_frame(FIXTURE).expect("valid SSD frame");
    let decoded = NmeaSentence::parse(&frame);
    let encoded = decoded.to_sentence("AI").expect("encode SSD");
    assert_eq!(encoded.trim_end(), FIXTURE);
    let reparsed = parse_frame(&encoded).expect("re-parse SSD");
    assert_eq!(NmeaSentence::parse(&reparsed), decoded);
}

#[test]
fn roundtrip() {
    let original = NmeaSentence::Ssd(Ssd {
        call_sign: Some("@@@@@@@".into()),
        ..Default::default()
    });
    let encoded = original.to_sentence("AI").expect("encode SSD");
    let frame = parse_frame(&encoded).expect("re-parse SSD");
    assert_eq!(NmeaSentence::parse(&frame), original);
}
