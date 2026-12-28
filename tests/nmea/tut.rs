#![cfg(feature = "tut")]

use nmea_0183_rs::nmea::Tut;
use nmea_0183_rs::{NmeaSentence, parse_frame, parse_frame_into};

// Fixture published in NMEA 0183 v3.01, "TUT - Transmission of Multi-language Text":
// https://www.plaisance-pratique.com/IMG/pdf/NMEA0183-2.pdf
const FIXTURE: &str = "$INTUT,SD,01,01,1,A,5368616C6C6F7720576174657221*4B";

#[test]
fn decode_encode() {
    let frame = parse_frame(FIXTURE).expect("fixture checksum");
    let decoded = NmeaSentence::parse(&frame);
    let mut encoded = String::from("previous frame");
    decoded
        .to_sentence_into("IN", &mut encoded)
        .expect("encode");
    assert_eq!(encoded.trim_end(), FIXTURE);
    let frame = parse_frame(&encoded).expect("encoded frame checksum");
    assert_eq!(NmeaSentence::parse(&frame), decoded);
}

#[test]
fn dispatch() {
    let frame = parse_frame(FIXTURE).expect("fixture checksum");
    let expected = NmeaSentence::Tut(Tut::parse(&frame.fields));
    let mut fields = Vec::new();
    let borrowed = parse_frame_into(FIXTURE, &mut fields).expect("borrowed frame");
    assert_eq!(NmeaSentence::parse(&frame), expected);
    assert_eq!(NmeaSentence::parse_ref(borrowed), expected);
}

#[test]
fn tut_values_nmea_301() {
    let frame = parse_frame(FIXTURE).expect("valid NMEA 3.01 TUT frame");
    let tut = Tut::parse(&frame.fields);

    assert_eq!(tut.source_identifier.as_deref(), Some("SD"));
    assert_eq!(tut.total_sentences.as_deref(), Some("01"));
    assert_eq!(tut.sentence_number.as_deref(), Some("01"));
    assert_eq!(tut.sequential_message_identifier, Some(1));
    assert_eq!(tut.translation_code.as_deref(), Some("A"));
    assert_eq!(
        tut.text_body.as_deref(),
        Some("5368616C6C6F7720576174657221")
    );
}

#[test]
fn roundtrip() {
    let original = NmeaSentence::Tut(Tut {
        translation_code: Some("PXYZ".into()),
        total_sentences: Some("0A".into()),
        text_body: Some("0041".into()),
        ..Default::default()
    });
    let encoded = original.to_sentence("IN").expect("encode");
    let frame = parse_frame(&encoded).expect("encoded frame checksum");
    assert_eq!(NmeaSentence::parse(&frame), original);
}
