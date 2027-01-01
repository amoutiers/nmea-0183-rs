#![cfg(feature = "air")]

use nmea_0183_rs::nmea::sentences::Air;
use nmea_0183_rs::{NmeaSentence, parse_frame};

// BSH AIS test report 734.2/0048-1/2003, test AIAIR_35_5.sst.
// The report includes a trailing empty field beyond the eight AIR data fields.
const FIXTURE: &str = "$AIAIR,000005002,3,,5,,000007001,5,,*4C";

#[test]
fn dispatch() {
    let frame = parse_frame(FIXTURE).expect("valid AIR frame");
    assert!(matches!(NmeaSentence::parse(&frame), NmeaSentence::Air(_)));
}

#[test]
fn decode_encode() {
    let frame = parse_frame(FIXTURE).expect("valid AIR frame");
    let decoded = NmeaSentence::parse(&frame);
    let encoded = decoded.to_sentence("AI").expect("encode AIR");
    assert_eq!(encoded.trim_end(), "$AIAIR,000005002,3,,5,,000007001,5,*60");
    let reparsed = parse_frame(&encoded).expect("re-parse AIR");
    assert_eq!(NmeaSentence::parse(&reparsed), decoded);
}

// Twelve-field layout: Furuno FA-170 installation manual, appendix 2.
// https://www.manualslib.com/manual/1216545/Furuno-Fa-170.html?page=48
#[test]
fn keeps_channel_and_response_slots_furuno() {
    let line = "$AIAIR,000005002,3,,5,,000007001,5,,A,10,20,30*21";
    let air = NmeaSentence::parse(&parse_frame(line).expect("valid"));
    assert_eq!(air.to_sentence("AI").expect("encode").trim(), line);
}

#[test]
fn roundtrip() {
    let original = NmeaSentence::Air(Air {
        station_1_mmsi: Some("000005002".into()),
        station_1_message_1: Some("3".into()),
        ..Default::default()
    });
    let encoded = original.to_sentence("AI").expect("encode AIR");
    let frame = parse_frame(&encoded).expect("re-parse AIR");
    assert_eq!(NmeaSentence::parse(&frame), original);
}
