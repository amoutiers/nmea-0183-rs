#![cfg(feature = "sm1")]

use nmea_0183_rs::nmea::Sm1;
use nmea_0183_rs::{NmeaEncodable, NmeaSentence, parse_frame, parse_frame_into};

// Synthetic fixture following the field layout of IEC 61162-1:2024 §8.3.92.
const FIXTURE: &str = "$CSSM1,A,1234,010345,007,2,1,31,00,2024,03,02,07,05,04*4C";

fn expected() -> Sm1 {
    Sm1 {
        status: Some('A'),
        message_number: Some(1234),
        les_sequence: Some(10345),
        les_id: Some(7),
        ocean_region: Some(2),
        priority: Some(1),
        service: Some(31),
        presentation: Some(0),
        year: Some(2024),
        month: Some(3),
        day: Some(2),
        hour: Some(7),
        minute: Some(5),
        address: Some(4),
    }
}

#[test]
fn decode_encode() {
    let frame = parse_frame(FIXTURE).expect("fixture checksum");
    let decoded = NmeaSentence::parse(&frame);
    let mut encoded = String::from("previous frame");
    decoded
        .to_sentence_into("CS", &mut encoded)
        .expect("encode");
    assert_eq!(encoded.strip_suffix("\r\n"), Some(FIXTURE));
    let frame = parse_frame(&encoded).expect("encoded frame checksum");
    assert_eq!(NmeaSentence::parse(&frame), decoded);
}

#[test]
fn dispatch() {
    let frame = parse_frame(FIXTURE).expect("fixture checksum");
    let expected = NmeaSentence::Sm1(Sm1::parse(&frame.fields));
    let mut fields = Vec::new();
    parse_frame_into("$GPGGA,1,2,3,4,5*4B", &mut fields).expect("prime field buffer");
    let borrowed = parse_frame_into(FIXTURE, &mut fields).expect("borrowed frame");
    assert_eq!(NmeaSentence::parse(&frame), expected);
    assert_eq!(NmeaSentence::parse_ref(borrowed), expected);
}

#[test]
fn roundtrip() {
    let original = NmeaSentence::Sm1(expected());
    let encoded = original.to_sentence("CS").expect("encode");
    let frame = parse_frame(&encoded).expect("encoded frame checksum");
    assert_eq!(NmeaSentence::parse(&frame), original);
}

#[test]
fn sm1_all_ships_synthetic() {
    const SENTENCE: &str = "$CSSM1,A,1234,010345,007,2,1,00,00,2024,03,02,07,05,00*4A";
    let expected = Sm1 {
        service: Some(0),
        address: Some(0),
        ..expected()
    };
    let frame = parse_frame(SENTENCE).expect("fixture checksum");
    assert_eq!(Sm1::parse(&frame.fields), expected);
    let encoded = expected.to_sentence("CS").expect("encode");
    assert_eq!(encoded.strip_suffix("\r\n"), Some(SENTENCE));
}

#[test]
fn sm1_values_synthetic() {
    let frame = parse_frame(FIXTURE).expect("fixture checksum");
    assert_eq!(Sm1::parse(&frame.fields), expected());
}
