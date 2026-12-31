#![cfg(feature = "nrm")]

use nmea_0183_rs::nmea::Nrm;
use nmea_0183_rs::{NmeaSentence, parse_frame, parse_frame_into};

// pynmeagps fixture in external_fixtures/pynmeagps/maritime.nmea.
const FIXTURE: &str = "$INNRM,2,1,00001E1F,00000023,C*38";

#[test]
fn decode_encode() {
    let frame = parse_frame(FIXTURE).expect("fixture checksum");
    let decoded = NmeaSentence::parse(&frame);
    let mut encoded = String::from("previous frame");
    decoded
        .to_sentence_into("IN", &mut encoded)
        .expect("encode");
    assert_eq!(encoded.strip_suffix("\r\n"), Some(FIXTURE));
    let frame = parse_frame(&encoded).expect("encoded frame checksum");
    assert_eq!(NmeaSentence::parse(&frame), decoded);
}

#[test]
fn dispatch() {
    let frame = parse_frame(FIXTURE).expect("fixture checksum");
    let expected = NmeaSentence::Nrm(Nrm::parse(&frame.fields));
    let mut fields = Vec::new();
    parse_frame_into("$GPGGA,1,2,3,4,5*4B", &mut fields).expect("prime field buffer");
    let borrowed = parse_frame_into(FIXTURE, &mut fields).expect("borrowed frame");
    assert_eq!(NmeaSentence::parse(&frame), expected);
    assert_eq!(NmeaSentence::parse_ref(borrowed), expected);
}

#[test]
fn nrm_values_pynmeagps() {
    let frame = parse_frame(FIXTURE).expect("fixture checksum");
    let decoded = Nrm::parse(&frame.fields);
    assert_eq!(decoded.function, Some('2'));
    assert_eq!(decoded.frequency_table, Some('1'));
    assert_eq!(decoded.transmit_coverage_mask.as_deref(), Some("00001E1F"));
    assert_eq!(decoded.message_type_mask.as_deref(), Some("00000023"));
    assert_eq!(decoded.status, Some('C'));
}

#[test]
fn roundtrip() {
    let original = NmeaSentence::Nrm(Nrm {
        function: Some('0'),
        frequency_table: Some('2'),
        transmit_coverage_mask: Some("00001E1F".into()),
        message_type_mask: Some("03FFFFFF".into()),
        status: Some('C'),
    });
    let encoded = original.to_sentence("IN").expect("encode");
    let frame = parse_frame(&encoded).expect("encoded frame checksum");
    assert_eq!(NmeaSentence::parse(&frame), original);
}
