use nmea_0183_rs::nmea::sentences::Slm;
use nmea_0183_rs::{NmeaEncodable, parse_frame};

// Synthetic fixture based on IEC 61162-1:2024 §8.3.91.
const FIXTURE: &str = "$IISLM,1,O,Aux station,M,FU*48";

fn expected() -> Slm {
    Slm {
        system_status: Some(1),
        location: Some('O'),
        location_description: Some("Aux station".into()),
        mode: Some('M'),
        submode: Some("FU".into()),
    }
}

#[test]
fn slm_empty() {
    assert_eq!(Slm::parse(&[]), Slm::default());
    let encoded = Slm::default()
        .to_sentence("II")
        .expect("encode empty fields");
    let frame = parse_frame(&encoded).expect("parse empty frame");
    assert_eq!(Slm::parse(&frame.fields), Slm::default());
}

#[test]
fn slm_encode_roundtrip() {
    let original = expected();
    let encoded = original.to_sentence("II").expect("encode");
    assert_eq!(encoded.trim_end(), FIXTURE);
    let frame = parse_frame(&encoded).expect("parse encoded frame");
    assert_eq!(Slm::parse(&frame.fields), original);
}

#[test]
fn slm_values_synthetic() {
    let frame = parse_frame(FIXTURE).expect("fixture checksum");
    assert_eq!(frame.sentence_type, "SLM");
    assert_eq!(Slm::parse(&frame.fields), expected());
}
