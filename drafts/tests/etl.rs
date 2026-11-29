use nmea_0183_rs::nmea::sentences::Etl;
use nmea_0183_rs::{NmeaEncodable, parse_frame};

// Synthetic fixture based on IEC 61162-1:2024 §8.3.34.
const FIXTURE: &str = "$ETETL,120102.25,O,01,20,P,2*4B";

fn expected() -> Etl {
    Etl {
        event_time_utc: Some("120102.25".into()),
        message_type: Some('O'),
        telegraph_position: Some(1),
        sub_telegraph_position: Some(20),
        operating_location: Some('P'),
        engine_number: Some(2),
    }
}

#[test]
fn etl_empty() {
    assert_eq!(Etl::parse(&[]), Etl::default());
    let encoded = Etl::default()
        .to_sentence("ET")
        .expect("encode empty fields");
    let frame = parse_frame(&encoded).expect("parse empty frame");
    assert_eq!(Etl::parse(&frame.fields), Etl::default());
}

#[test]
fn etl_encode_roundtrip() {
    let original = expected();
    let encoded = original.to_sentence("ET").expect("encode");
    assert_eq!(encoded.trim_end(), FIXTURE);
    let frame = parse_frame(&encoded).expect("parse encoded frame");
    assert_eq!(Etl::parse(&frame.fields), original);
}

#[test]
fn etl_values_synthetic() {
    let frame = parse_frame(FIXTURE).expect("fixture checksum");
    assert_eq!(frame.sentence_type, "ETL");
    assert_eq!(Etl::parse(&frame.fields), expected());
}
