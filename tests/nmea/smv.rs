#![cfg(feature = "smv")]

use nmea_0183_rs::nmea::Smv;
use nmea_0183_rs::{NmeaSentence, parse_frame, parse_frame_into};

// IEC 61162-1:2024, §8.3.97, example 2 (p. 124).
const FIXTURE: &str =
    "$CSSMV,1,,4,123123,123456789,TEST56,1234.567,N,12345.678,W,2018,01,22,12,34,D*12";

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
    let expected = NmeaSentence::Smv(Smv::parse(&frame.fields));
    let mut fields = Vec::new();
    parse_frame_into("$GPGGA,1,2,3,4,5*4B", &mut fields).expect("prime field buffer");
    let borrowed = parse_frame_into(FIXTURE, &mut fields).expect("borrowed frame");
    assert_eq!(NmeaSentence::parse(&frame), expected);
    assert_eq!(NmeaSentence::parse_ref(borrowed), expected);
}

#[test]
fn smv_values_iec() {
    let frame = parse_frame(FIXTURE).expect("fixture checksum");
    let decoded = Smv::parse(&frame.fields);
    assert_eq!(decoded.total_sentences, Some(1));
    assert_eq!(decoded.sentence_number, None);
    assert_eq!(decoded.sequential_message_id, Some(4));
    assert_eq!(decoded.message_number, Some(123123));
    assert_eq!(decoded.mmsi.as_deref(), Some("123456789"));
    assert_eq!(decoded.vessel_name.as_deref(), Some("TEST56"));
    assert!((decoded.latitude.expect("latitude") - 1234.567).abs() < 1e-8);
    assert_eq!(decoded.ns, Some('N'));
    assert!((decoded.longitude.expect("longitude") - 12345.678).abs() < 1e-8);
    assert_eq!(decoded.ew, Some('W'));
    assert_eq!(decoded.year.as_deref(), Some("2018"));
    assert_eq!(decoded.month.as_deref(), Some("01"));
    assert_eq!(decoded.day.as_deref(), Some("22"));
    assert_eq!(decoded.hour.as_deref(), Some("12"));
    assert_eq!(decoded.minute.as_deref(), Some("34"));
    assert_eq!(decoded.status, Some('D'));
}

#[test]
fn roundtrip() {
    let original = NmeaSentence::Smv(Smv {
        total_sentences: Some(1),
        message_number: Some(12),
        mmsi: Some("012345678".into()),
        latitude: Some(12.3456),
        ns: Some('S'),
        longitude: Some(30.1234),
        ew: Some('E'),
        status: Some('C'),
        ..Default::default()
    });
    let encoded = original.to_sentence("CS").expect("encode");
    let frame = parse_frame(&encoded).expect("encoded frame checksum");
    assert_eq!(NmeaSentence::parse(&frame), original);
}

#[test]
fn smv_multipart_and_cancellation_iec() {
    const FRAMES: [(&str, Option<u8>, char); 3] = [
        // Example 3 prints a period before N. The hemisphere is a separate field,
        // so use a comma and recompute the checksum (37).
        (
            "$CSSMV,2,1,5,12,123456789,,1234.5678,N,12345.6789,W,2018,01,23,12,34,D*37",
            Some(1),
            'D',
        ),
        (
            // Add the missing empty field before D and recompute the checksum (09).
            "$CSSMV,2,2,5,12,123456789,MAXIMUM LENGTH FOR VESSEL NAME,,,,,,,,,,D*09",
            Some(2),
            'D',
        ),
        ("$CSSMV,1,,5,12,123456789,,,,,,,,,,,C*2D", None, 'C'),
    ];

    let mut fields = Vec::new();
    let mut encoded = String::new();
    for (wire, sentence_number, status) in FRAMES {
        let frame = parse_frame_into(wire, &mut fields).expect("fixture checksum");
        let decoded = NmeaSentence::parse_ref(frame);
        let NmeaSentence::Smv(value) = &decoded else {
            panic!("expected SMV");
        };
        assert_eq!(value.sentence_number, sentence_number);
        assert_eq!(value.sequential_message_id, Some(5));
        assert_eq!(value.message_number, Some(12));
        assert_eq!(value.status, Some(status));
        decoded
            .to_sentence_into("CS", &mut encoded)
            .expect("encode");
        assert_eq!(encoded.strip_suffix("\r\n"), Some(wire));
    }
}
