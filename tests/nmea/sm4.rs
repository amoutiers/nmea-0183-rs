#![cfg(feature = "sm4")]

use nmea_0183_rs::nmea::Sm4;
use nmea_0183_rs::{EncodeError, NmeaEncodable, NmeaSentence, parse_frame, parse_frame_into};

// Synthetic fixture following the field layout of IEC 61162-1:2024 §8.3.95.
const FIXTURE: &str =
    "$CSSM4,A,1234,010345,007,2,1,04,00,2024,03,02,07,05,6000,N,01000,W,30,025*7D";

fn expected() -> Sm4 {
    Sm4 {
        status: Some('A'),
        message_number: Some(1234),
        les_sequence: Some(10345),
        les_id: Some(7),
        ocean_region: Some(2),
        priority: Some(1),
        service: Some(4),
        presentation: Some(0),
        year: Some(2024),
        month: Some(3),
        day: Some(2),
        hour: Some(7),
        minute: Some(5),
        southwest_latitude_deg: Some(60),
        north_south: Some('N'),
        southwest_longitude_deg: Some(10),
        east_west: Some('W'),
        north_extent_deg: Some(30),
        east_extent_deg: Some(25),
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
    let expected = NmeaSentence::Sm4(Sm4::parse(&frame.fields));
    let mut fields = Vec::new();
    parse_frame_into("$GPGGA,1,2,3,4,5*4B", &mut fields).expect("prime field buffer");
    let borrowed = parse_frame_into(FIXTURE, &mut fields).expect("borrowed frame");
    assert_eq!(NmeaSentence::parse(&frame), expected);
    assert_eq!(NmeaSentence::parse_ref(borrowed), expected);
}

#[test]
fn roundtrip() {
    let original = NmeaSentence::Sm4(expected());
    let encoded = original.to_sentence("CS").expect("encode");
    let frame = parse_frame(&encoded).expect("encoded frame checksum");
    assert_eq!(NmeaSentence::parse(&frame), original);
}

#[test]
fn sm4_coordinate_limits_synthetic() {
    let area = Sm4 {
        southwest_latitude_deg: Some(90),
        southwest_longitude_deg: Some(180),
        ..expected()
    };
    let fields = area.encode().expect("encode coordinate limits");
    assert_eq!((&fields[13][..], &fields[15][..]), ("9000", "18000"));
    let fields: Vec<&str> = fields.iter().map(String::as_str).collect();
    assert_eq!(Sm4::parse(&fields), area);
}

#[test]
fn sm4_decimal_minutes_synthetic() {
    // The Lars Thrane LT-3100S manual (95-102251 Rev. 1.03, p. 196) gives llll.ll and yyyyy.yy.
    const SENTENCE: &str =
        "$CSSM4,A,1234,010345,007,2,1,04,00,2024,03,02,07,05,6000.00,N,01000.00,W,30,025*7D";
    let frame = parse_frame(SENTENCE).expect("fixture checksum");
    assert_eq!(Sm4::parse(&frame.fields), expected());
}

#[test]
fn sm4_nonzero_minutes_synthetic() {
    const SENTENCE: &str =
        "$CSSM4,A,1234,010345,007,2,1,04,00,2024,03,02,07,05,6030,N,01030,W,30,025*7D";
    let expected = Sm4 {
        southwest_latitude_deg: None,
        southwest_longitude_deg: None,
        ..expected()
    };
    let frame = parse_frame(SENTENCE).expect("fixture checksum");
    assert_eq!(Sm4::parse(&frame.fields), expected);
}

#[test]
fn sm4_out_of_range_received_synthetic() {
    let mut fields = expected().encode().expect("encode");
    fields[13] = "9100".into();
    fields[15] = "18100".into();
    let fields: Vec<&str> = fields.iter().map(String::as_str).collect();
    let decoded = Sm4::parse(&fields);
    assert_eq!(decoded.southwest_latitude_deg, None);
    assert_eq!(decoded.southwest_longitude_deg, None);
}

#[test]
fn sm4_out_of_range_rejected_synthetic() {
    for (latitude, longitude) in [(91, 34), (56, 181)] {
        let area = Sm4 {
            southwest_latitude_deg: Some(latitude),
            southwest_longitude_deg: Some(longitude),
            ..expected()
        };
        assert_eq!(area.encode(), Err(EncodeError::InvalidCoordinate));
        let mut out = String::from("previous frame");
        assert_eq!(
            area.to_sentence_into("CS", &mut out),
            Err(EncodeError::InvalidCoordinate)
        );
        assert!(out.is_empty());
    }
}

#[test]
fn sm4_partial_address_synthetic() {
    const SENTENCE: &str = "$CSSM4,V,1234,010345,007,2,1,04,00,2024,03,02,07,05,,,01000,W,,025*21";
    let expected = Sm4 {
        status: Some('V'),
        southwest_latitude_deg: None,
        north_south: None,
        north_extent_deg: None,
        ..expected()
    };
    let frame = parse_frame(SENTENCE).expect("fixture checksum");
    assert_eq!(Sm4::parse(&frame.fields), expected);
    let encoded = expected.to_sentence("CS").expect("encode");
    assert_eq!(encoded.strip_suffix("\r\n"), Some(SENTENCE));
}

#[test]
fn sm4_values_synthetic() {
    let frame = parse_frame(FIXTURE).expect("fixture checksum");
    assert_eq!(Sm4::parse(&frame.fields), expected());
}
