#![cfg(feature = "akd")]

use nmea_0183_rs::nmea::sentences::Akd;
use nmea_0183_rs::{NmeaSentence, parse_frame};

// Synthetic fixture based on IEC 61162-1:2024, §8.3.11.
const FIXTURE: &str = "$FRAKD,120102.25,FR,OT,02,005,FR,CP,07*4B";

#[test]
fn dispatch() {
    let frame = parse_frame(FIXTURE).expect("fixture checksum");
    assert_eq!(
        NmeaSentence::parse(&frame),
        NmeaSentence::Akd(Akd::parse(&frame.fields))
    );
}

#[test]
fn decode_encode() {
    let frame = parse_frame(FIXTURE).expect("fixture checksum");
    let original = NmeaSentence::parse(&frame);
    let encoded = original.to_sentence("FR").expect("encode AKD");
    let frame = parse_frame(&encoded).expect("decode encoded AKD");
    assert_eq!(NmeaSentence::parse(&frame), original);
}

#[test]
fn roundtrip() {
    let original = NmeaSentence::Akd(Akd {
        acknowledging_instance: Some(5),
        ..Akd::default()
    });
    let encoded = original.to_sentence("FR").expect("encode AKD");
    let frame = parse_frame(&encoded).expect("decode encoded AKD");
    assert_eq!(NmeaSentence::parse(&frame), original);
}
