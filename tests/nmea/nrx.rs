#![cfg(feature = "nrx")]

use nmea_0183_rs::nmea::Nrx;
use nmea_0183_rs::{NmeaSentence, parse_frame, parse_frame_into};

// pynmeagps fixture in external_fixtures/pynmeagps/maritime.nmea (first NRX sentence).
const FIXTURE: &str =
    "$CRNRX,007,001,00,IE69,1,135600,27,06,2001,241,3,A,============================*09";

#[test]
fn decode_encode() {
    let frame = parse_frame(FIXTURE).expect("fixture checksum");
    let decoded = NmeaSentence::parse(&frame);
    let mut encoded = String::from("previous frame");
    decoded
        .to_sentence_into("CR", &mut encoded)
        .expect("encode");
    assert_eq!(encoded.strip_suffix("\r\n"), Some(FIXTURE));
    let frame = parse_frame(&encoded).expect("encoded frame checksum");
    assert_eq!(NmeaSentence::parse(&frame), decoded);
}

#[test]
fn dispatch() {
    let frame = parse_frame(FIXTURE).expect("fixture checksum");
    let expected = NmeaSentence::Nrx(Nrx::parse(&frame.fields));
    let mut fields = Vec::new();
    parse_frame_into("$GPGGA,1,2,3,4,5*4B", &mut fields).expect("prime field buffer");
    let borrowed = parse_frame_into(FIXTURE, &mut fields).expect("borrowed frame");
    assert_eq!(NmeaSentence::parse(&frame), expected);
    assert_eq!(NmeaSentence::parse_ref(borrowed), expected);
}

#[test]
fn nrx_values_pynmeagps() {
    let frame = parse_frame(FIXTURE).expect("fixture checksum");
    let decoded = Nrx::parse(&frame.fields);
    assert_eq!(decoded.total_sentences, Some(7));
    assert_eq!(decoded.sentence_number, Some(1));
    assert_eq!(decoded.sequence_id, Some(0));
    assert_eq!(decoded.message_code.as_deref(), Some("IE69"));
    assert_eq!(decoded.frequency_table, Some('1'));
    assert_eq!(decoded.time.as_deref(), Some("135600"));
    assert_eq!(decoded.day, Some(27));
    assert_eq!(decoded.month, Some(6));
    assert_eq!(decoded.year, Some(2001));
    assert_eq!(decoded.total_characters, Some(241));
    assert_eq!(decoded.bad_characters, Some(3));
    assert_eq!(decoded.status, Some('A'));
    assert_eq!(
        decoded.body.as_deref(),
        Some("============================")
    );
}

#[test]
fn roundtrip() {
    let original = NmeaSentence::Nrx(Nrx {
        total_sentences: Some(999),
        sentence_number: Some(256),
        sequence_id: Some(99),
        message_code: None,
        frequency_table: Some('4'),
        time: Some("001234.50".into()),
        day: Some(2),
        month: Some(3),
        year: Some(2001),
        total_characters: Some(66_000),
        bad_characters: Some(0),
        status: Some('V'),
        body: Some("HF-MSI^0D^0A".into()),
    });
    let encoded = original.to_sentence("CR").expect("encode");
    let frame = parse_frame(&encoded).expect("encoded frame checksum");
    assert_eq!(NmeaSentence::parse(&frame), original);
}

#[test]
fn nrx_continuation_pynmeagps() {
    // Second fragment of the same message, with only the correlation fields and body.
    const CONTINUATION: &str =
        "$CRNRX,007,002,00,,,,,,,,,,========^0D^0AISSUED ON SATURDAY 06 JANUARY 2001.*29";
    let frame = parse_frame(CONTINUATION).expect("fixture checksum");
    let expected = Nrx {
        total_sentences: Some(7),
        sentence_number: Some(2),
        sequence_id: Some(0),
        body: Some("========^0D^0AISSUED ON SATURDAY 06 JANUARY 2001.".into()),
        ..Default::default()
    };
    let decoded = NmeaSentence::parse(&frame);
    assert_eq!(decoded, NmeaSentence::Nrx(expected));
    let encoded = decoded.to_sentence("CR").expect("encode");
    assert_eq!(encoded.strip_suffix("\r\n"), Some(CONTINUATION));
}
