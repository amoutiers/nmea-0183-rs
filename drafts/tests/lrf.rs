use nmea_0183_rs::nmea::sentences::Lrf;
use nmea_0183_rs::{NmeaEncodable, parse_frame};

// Synthetic fixture based on IEC 61162-1:2024 §8.3.62.
const FIXTURE: &str = "$AILRF,6,003123456,TEST SHIP,ABCEF,22342*3C";

fn expected() -> Lrf {
    Lrf {
        sequence: Some(6),
        requestor_mmsi: Some("003123456".into()),
        requestor_name: Some("TEST SHIP".into()),
        requested_functions: Some("ABCEF".into()),
        reply_status: Some("22342".into()),
    }
}

#[test]
fn lrf_empty() {
    assert_eq!(Lrf::parse(&[]), Lrf::default());
    let encoded = Lrf::default()
        .to_sentence("AI")
        .expect("encode empty fields");
    let frame = parse_frame(&encoded).expect("parse empty frame");
    assert_eq!(Lrf::parse(&frame.fields), Lrf::default());
}

#[test]
fn lrf_encode_roundtrip() {
    let original = expected();
    let encoded = original.to_sentence("AI").expect("encode");
    assert_eq!(encoded.trim_end(), FIXTURE);
    let frame = parse_frame(&encoded).expect("parse encoded frame");
    assert_eq!(Lrf::parse(&frame.fields), original);
}

#[test]
fn lrf_values_synthetic() {
    let frame = parse_frame(FIXTURE).expect("fixture checksum");
    assert_eq!(frame.sentence_type, "LRF");
    assert_eq!(Lrf::parse(&frame.fields), expected());
}

#[test]
fn lrf_request_synthetic() {
    // Synthetic fixture based on IEC 61162-1:2024 §8.3.62.
    let fixture = "$AILRF,6,003123456,TEST SHIP,ABCEF,*09";
    let frame = parse_frame(fixture).expect("fixture checksum");
    let expected = Lrf {
        sequence: Some(6),
        requestor_mmsi: Some("003123456".into()),
        requestor_name: Some("TEST SHIP".into()),
        requested_functions: Some("ABCEF".into()),
        reply_status: None,
    };
    assert_eq!(Lrf::parse(&frame.fields), expected);
    let encoded = expected.to_sentence("AI").expect("encode");
    assert_eq!(encoded.trim_end(), fixture);
}
