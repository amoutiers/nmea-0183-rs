use nmea_0183_rs::nmea::sentences::Nsr;
use nmea_0183_rs::{NmeaEncodable, parse_frame};

// Synthetic fixture based on IEC 61162-1:2024 §8.3.74.
const FIXTURE: &str = "$INNSR,P,A,F,V,D,N,N,A,P,V,W,P,N*2F";

fn expected() -> Nsr {
    Nsr {
        heading_integrity: Some('P'),
        heading_plausibility: Some('A'),
        position_integrity: Some('F'),
        position_plausibility: Some('V'),
        stw_integrity: Some('D'),
        stw_plausibility: Some('N'),
        ground_integrity: Some('N'),
        ground_plausibility: Some('A'),
        depth_integrity: Some('P'),
        depth_plausibility: Some('V'),
        stw_mode: Some('W'),
        time_integrity: Some('P'),
        time_plausibility: Some('N'),
    }
}

#[test]
fn nsr_empty() {
    assert_eq!(Nsr::parse(&[]), Nsr::default());
    let encoded = Nsr::default()
        .to_sentence("IN")
        .expect("encode empty fields");
    let frame = parse_frame(&encoded).expect("parse empty frame");
    assert_eq!(Nsr::parse(&frame.fields), Nsr::default());
}

#[test]
fn nsr_encode_roundtrip() {
    let original = expected();
    let encoded = original.to_sentence("IN").expect("encode");
    assert_eq!(encoded.trim_end(), FIXTURE);
    let frame = parse_frame(&encoded).expect("parse encoded frame");
    assert_eq!(Nsr::parse(&frame.fields), original);
}

#[test]
fn nsr_values_synthetic() {
    let frame = parse_frame(FIXTURE).expect("fixture checksum");
    assert_eq!(frame.sentence_type, "NSR");
    assert_eq!(Nsr::parse(&frame.fields), expected());
}
