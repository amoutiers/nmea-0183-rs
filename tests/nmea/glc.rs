#![cfg(feature = "glc")]

use nmea_0183_rs::nmea::Glc;
use nmea_0183_rs::{NmeaSentence, parse_frame, parse_frame_into};

// James Carroll, Performance Analysis of an Integrated GPS/Loran-C Tracking System, ION AM 2005, Fig. 3.
const FIXTURE: &str = "$LCGLC,9610,0.0,A,,,29658.0232,A,41180.0079,A,58421.9709,A,72894.2738,A*08";

#[test]
fn dispatch() {
    let frame = parse_frame(FIXTURE).expect("valid fixture checksum");
    let expected = NmeaSentence::Glc(Glc::parse(&frame.fields));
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
        .to_sentence_into("LC", &mut encoded)
        .expect("encode GLC");
    assert_eq!(
        encoded.trim_end(),
        "$LCGLC,9610,0,A,,,29658.0232,A,41180.0079,A,58421.9709,A,72894.2738,A*16"
    );
    let frame = parse_frame(&encoded).expect("decode encoded GLC");
    assert_eq!(NmeaSentence::parse(&frame), original);
}

#[test]
fn roundtrip() {
    let original = NmeaSentence::Glc(Glc {
        gri: Some(123),
        td4: Some(58_421.970_9),
        ..Glc::default()
    });
    let encoded = original.to_sentence("LC").expect("encode GLC");
    let frame = parse_frame(&encoded).expect("decode encoded GLC");
    assert_eq!(frame.fields[0], "0123");
    assert_eq!(frame.fields[9], "58421.9709");
    assert_eq!(NmeaSentence::parse(&frame), original);
}
