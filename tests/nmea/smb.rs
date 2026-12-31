#![cfg(feature = "smb")]

use nmea_0183_rs::nmea::Smb;
use nmea_0183_rs::{NmeaSentence, parse_frame, parse_frame_into};

// IEC 61162-1:2024, §8.3.96 (p. 122), final example fragment.
const FIXTURE: &str = "$CSSMB,008,008,0,123456,^0A     DUTY OFFICER*36";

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
    let expected = NmeaSentence::Smb(Smb::parse(&frame.fields));
    let mut fields = Vec::new();
    parse_frame_into("$GPGGA,1,2,3,4,5*4B", &mut fields).expect("prime field buffer");
    let borrowed = parse_frame_into(FIXTURE, &mut fields).expect("borrowed frame");
    assert_eq!(NmeaSentence::parse(&frame), expected);
    assert_eq!(NmeaSentence::parse_ref(borrowed), expected);
}

#[test]
fn smb_values_iec() {
    let frame = parse_frame(FIXTURE).expect("fixture checksum");
    let decoded = Smb::parse(&frame.fields);
    assert_eq!(decoded.total_sentences, Some(8));
    assert_eq!(decoded.sentence_number, Some(8));
    assert_eq!(decoded.sequence_id, Some(0));
    assert_eq!(decoded.message_number, Some(123456));
    assert_eq!(decoded.body.as_deref(), Some("^0A     DUTY OFFICER"));
}

#[test]
fn roundtrip() {
    let original = NmeaSentence::Smb(Smb {
        total_sentences: Some(999),
        sentence_number: Some(256),
        sequence_id: Some(9),
        message_number: Some(123_456_789),
        body: Some(" PARTIAL_TEXT^0D^0A ".into()),
    });
    let encoded = original.to_sentence("CS").expect("encode");
    let frame = parse_frame(&encoded).expect("encoded frame checksum");
    assert_eq!(NmeaSentence::parse(&frame), original);
}

#[test]
fn smb_first_fragment_pynmeagps() {
    const FIRST: &str =
        "$CSSMB,008,001,0,123456,FROM:Maritime Rescue Coordination Centre xxx^0D)0ATO:*48";
    let frame = parse_frame(FIRST).expect("fixture checksum");
    let expected = Smb {
        total_sentences: Some(8),
        sentence_number: Some(1),
        sequence_id: Some(0),
        message_number: Some(123456),
        body: Some("FROM:Maritime Rescue Coordination Centre xxx^0D)0ATO:".into()),
    };
    let decoded = NmeaSentence::parse(&frame);
    assert_eq!(decoded, NmeaSentence::Smb(expected));
    let encoded = decoded.to_sentence("CS").expect("encode");
    assert_eq!(encoded.strip_suffix("\r\n"), Some(FIRST));
}
