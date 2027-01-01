#![cfg(feature = "sm3")]

use nmea_0183_rs::nmea::Sm3;
use nmea_0183_rs::{EncodeError, NmeaEncodable, NmeaSentence, parse_frame, parse_frame_into};

// Synthetic fixture following the field layout of IEC 61162-1:2024 §8.3.94.
const FIXTURE: &str =
    "$CSSM3,A,1234,010345,007,2,1,14,00,2024,03,02,07,05,5600.0,N,03400.0,W,035*56";

fn expected() -> Sm3 {
    Sm3 {
        status: Some('A'),
        message_number: Some(1234),
        les_sequence: Some(10345),
        les_id: Some(7),
        ocean_region: Some(2),
        priority: Some(1),
        service: Some(14),
        presentation: Some(0),
        year: Some(2024),
        month: Some(3),
        day: Some(2),
        hour: Some(7),
        minute: Some(5),
        latitude: Some(5600.0),
        ns: Some('N'),
        longitude: Some(3400.0),
        ew: Some('W'),
        radius_nm: Some(35),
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
    let expected = NmeaSentence::Sm3(Sm3::parse(&frame.fields));
    let mut fields = Vec::new();
    parse_frame_into("$GPGGA,1,2,3,4,5*4B", &mut fields).expect("prime field buffer");
    let borrowed = parse_frame_into(FIXTURE, &mut fields).expect("borrowed frame");
    assert_eq!(NmeaSentence::parse(&frame), expected);
    assert_eq!(NmeaSentence::parse_ref(borrowed), expected);
}

#[test]
fn roundtrip() {
    let original = NmeaSentence::Sm3(expected());
    let encoded = original.to_sentence("CS").expect("encode");
    let frame = parse_frame(&encoded).expect("encoded frame checksum");
    assert_eq!(NmeaSentence::parse(&frame), original);
}

#[test]
fn sm3_coordinate_forms_synthetic() {
    // The Lars Thrane LT-3100S manual (95-102251 Rev. 1.03, p. 196) gives llll.ll and yyyyy.yy.
    for sentence in [
        "$CSSM3,A,1234,010345,007,2,1,14,00,2024,03,02,07,05,5600,N,03400,W,035*56",
        "$CSSM3,A,1234,010345,007,2,1,14,00,2024,03,02,07,05,5600.00,N,03400.00,W,035*56",
    ] {
        let frame = parse_frame(sentence).expect("fixture checksum");
        assert_eq!(Sm3::parse(&frame.fields), expected());
    }
}

#[test]
fn sm3_coordinate_limits_synthetic() {
    let area = Sm3 {
        latitude: Some(9000.0),
        longitude: Some(18000.0),
        ..expected()
    };
    let fields = area.encode().expect("encode coordinate limits");
    assert_eq!((&fields[13][..], &fields[15][..]), ("9000.0", "18000.0"));
    let fields: Vec<&str> = fields.iter().map(String::as_str).collect();
    assert_eq!(Sm3::parse(&fields), area);
}

#[test]
fn sm3_minutes_preserved_synthetic() {
    for (sentence, latitude, longitude, wire) in [
        (
            "$CSSM3,A,1234,010345,007,2,1,14,00,2024,03,02,07,05,5630.00,N,03430.00,W,035*56",
            5630.0,
            3430.0,
            ("5630.0", "03430.0"),
        ),
        (
            "$CSSM3,A,1234,010345,007,2,1,14,00,2024,03,02,07,05,5600.50,N,03400.50,W,035*56",
            5600.5,
            3400.5,
            ("5600.5", "03400.5"),
        ),
    ] {
        let frame = parse_frame(sentence).expect("fixture checksum");
        let decoded = Sm3::parse(&frame.fields);
        let expected = Sm3 {
            latitude: Some(latitude),
            longitude: Some(longitude),
            ..expected()
        };
        assert_eq!(decoded, expected);
        let encoded = decoded.to_sentence("CS").expect("encode");
        let frame = parse_frame(&encoded).expect("encoded frame checksum");
        assert_eq!((frame.fields[13], frame.fields[15]), wire);
        assert_eq!(Sm3::parse(&frame.fields), expected);
    }
}

#[test]
fn sm3_out_of_range_rejected_synthetic() {
    for (latitude, longitude) in [(9100.0, 3400.0), (5600.0, 18100.0), (5660.0, 3400.0)] {
        let area = Sm3 {
            latitude: Some(latitude),
            longitude: Some(longitude),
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
fn sm3_partial_address_synthetic() {
    const SENTENCE: &str = "$CSSM3,V,1234,010345,007,2,1,14,00,2024,03,02,07,05,,,03400.0,W,*24";
    let expected = Sm3 {
        status: Some('V'),
        latitude: None,
        ns: None,
        radius_nm: None,
        ..expected()
    };
    let frame = parse_frame(SENTENCE).expect("fixture checksum");
    assert_eq!(Sm3::parse(&frame.fields), expected);
    let encoded = expected.to_sentence("CS").expect("encode");
    assert_eq!(encoded.strip_suffix("\r\n"), Some(SENTENCE));
}

#[test]
fn sm3_values_synthetic() {
    let frame = parse_frame(FIXTURE).expect("fixture checksum");
    assert_eq!(Sm3::parse(&frame.fields), expected());
}
