use nmea_0183_rs::nmea::sentences::Gdc;
use nmea_0183_rs::{NmeaEncodable, parse_frame};

// Synthetic fixture based on IEC 61162-1:2024 §8.3.39.
const FIXTURE: &str = "$GPGDC,10,3,10,24,-12.75,133,345600,160.2,2.5,5*62";

fn expected() -> Gdc {
    Gdc {
        total_sentences: Some(10),
        sentence_number: Some(3),
        total_satellites: Some(10),
        satellite_id: Some(24),
        pseudorange_correction_m: Some(-12.75),
        issue_of_data: Some(133),
        epoch_time_s: Some(345600),
        modified_z_count_s: Some(160.2),
        udre_m: Some(2.5),
        signal_id: Some('5'),
    }
}

#[test]
fn gdc_empty() {
    assert_eq!(Gdc::parse(&[]), Gdc::default());
    let encoded = Gdc::default()
        .to_sentence("GP")
        .expect("encode empty fields");
    let frame = parse_frame(&encoded).expect("parse empty frame");
    assert_eq!(Gdc::parse(&frame.fields), Gdc::default());
}

#[test]
fn gdc_encode_roundtrip() {
    let original = expected();
    let encoded = original.to_sentence("GP").expect("encode");
    assert_eq!(encoded.trim_end(), FIXTURE);
    let frame = parse_frame(&encoded).expect("parse encoded frame");
    assert_eq!(Gdc::parse(&frame.fields), original);
}

#[test]
fn gdc_values_synthetic() {
    let frame = parse_frame(FIXTURE).expect("fixture checksum");
    assert_eq!(frame.sentence_type, "GDC");
    assert_eq!(Gdc::parse(&frame.fields), expected());
}

#[test]
fn gdc_malformed_correction_synthetic() {
    // Synthetic fixture based on IEC 61162-1:2024 §8.3.39.
    let fixture = "$GPGDC,10,3,10,24,NaN,133,345600,160.2,2.5,5*01";
    let frame = parse_frame(fixture).expect("fixture checksum");
    let expected = Gdc {
        total_sentences: Some(10),
        sentence_number: Some(3),
        total_satellites: Some(10),
        satellite_id: Some(24),
        pseudorange_correction_m: None,
        issue_of_data: Some(133),
        epoch_time_s: Some(345600),
        modified_z_count_s: Some(160.2),
        udre_m: Some(2.5),
        signal_id: Some('5'),
    };
    assert_eq!(Gdc::parse(&frame.fields), expected);
}
