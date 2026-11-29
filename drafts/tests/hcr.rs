use nmea_0183_rs::nmea::sentences::Hcr;
use nmea_0183_rs::{NmeaEncodable, parse_frame};

// Synthetic fixture based on IEC 61162-1:2024 §8.3.50.
const FIXTURE: &str = "$HEHCR,123.5,A,S,-2.0*6C";

fn expected() -> Hcr {
    Hcr {
        heading_true_deg: Some(123.5),
        mode: Some('A'),
        correction_state: Some('S'),
        correction_deg: Some(-2.0),
    }
}

#[test]
fn hcr_empty() {
    assert_eq!(Hcr::parse(&[]), Hcr::default());
    let encoded = Hcr::default()
        .to_sentence("HE")
        .expect("encode empty fields");
    let frame = parse_frame(&encoded).expect("parse empty frame");
    assert_eq!(Hcr::parse(&frame.fields), Hcr::default());
}

#[test]
fn hcr_encode_roundtrip() {
    let original = expected();
    let encoded = original.to_sentence("HE").expect("encode");
    assert_eq!(encoded.trim_end(), FIXTURE);
    let frame = parse_frame(&encoded).expect("parse encoded frame");
    assert_eq!(Hcr::parse(&frame.fields), original);
}

#[test]
fn hcr_values_synthetic() {
    let frame = parse_frame(FIXTURE).expect("fixture checksum");
    assert_eq!(frame.sentence_type, "HCR");
    assert_eq!(Hcr::parse(&frame.fields), expected());
}

#[test]
fn hcr_no_correction_synthetic() {
    // Synthetic fixture based on IEC 61162-1:2024 §8.3.50.
    let fixture = "$HEHCR,123.5,A,N,*70";
    let frame = parse_frame(fixture).expect("fixture checksum");
    let expected = Hcr {
        heading_true_deg: Some(123.5),
        mode: Some('A'),
        correction_state: Some('N'),
        correction_deg: None,
    };
    assert_eq!(Hcr::parse(&frame.fields), expected);
    let encoded = expected.to_sentence("HE").expect("encode");
    assert_eq!(encoded.trim_end(), fixture);
}

#[test]
fn hcr_rejects_non_finite_correction() {
    let invalid = Hcr {
        correction_deg: Some(f32::INFINITY),
        ..expected()
    };
    assert_eq!(
        invalid.encode(),
        Err(nmea_0183_rs::EncodeError::NonFiniteNumber)
    );
}
