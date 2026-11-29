use nmea_0183_rs::nmea::sentences::Lr1;
use nmea_0183_rs::{NmeaEncodable, parse_frame};

// Synthetic fixture based on IEC 61162-1:2024 §8.3.59.
const FIXTURE: &str = "$AILR1,6,003123456,000111222,TEST SHIP,TEST123,001234567*34";

fn expected() -> Lr1 {
    Lr1 {
        sequence: Some(6),
        responder_mmsi: Some("003123456".into()),
        requestor_mmsi: Some("000111222".into()),
        ship_name: Some("TEST SHIP".into()),
        call_sign: Some("TEST123".into()),
        imo_number: Some("001234567".into()),
    }
}

#[test]
fn lr1_empty() {
    assert_eq!(Lr1::parse(&[]), Lr1::default());
    let encoded = Lr1::default()
        .to_sentence("AI")
        .expect("encode empty fields");
    let frame = parse_frame(&encoded).expect("parse empty frame");
    assert_eq!(Lr1::parse(&frame.fields), Lr1::default());
}

#[test]
fn lr1_encode_roundtrip() {
    let original = expected();
    let encoded = original.to_sentence("AI").expect("encode");
    assert_eq!(encoded.trim_end(), FIXTURE);
    let frame = parse_frame(&encoded).expect("parse encoded frame");
    assert_eq!(Lr1::parse(&frame.fields), original);
}

#[test]
fn lr1_values_synthetic() {
    let frame = parse_frame(FIXTURE).expect("fixture checksum");
    assert_eq!(frame.sentence_type, "LR1");
    assert_eq!(Lr1::parse(&frame.fields), expected());
}

#[test]
fn lr1_no_ship_details_synthetic() {
    // Synthetic fixture based on IEC 61162-1:2024 §8.3.59.
    let fixture = "$AILR1,6,003123456,000111222,,,*16";
    let frame = parse_frame(fixture).expect("fixture checksum");
    let expected = Lr1 {
        sequence: Some(6),
        responder_mmsi: Some("003123456".into()),
        requestor_mmsi: Some("000111222".into()),
        ship_name: None,
        call_sign: None,
        imo_number: None,
    };
    assert_eq!(Lr1::parse(&frame.fields), expected);
    let encoded = expected.to_sentence("AI").expect("encode");
    assert_eq!(encoded.trim_end(), fixture);
}
