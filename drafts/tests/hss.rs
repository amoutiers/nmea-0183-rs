use nmea_0183_rs::nmea::sentences::Hss;
use nmea_0183_rs::{NmeaEncodable, parse_frame};

// Synthetic fixture based on IEC 61162-1:2024 §8.3.57.
const FIXTURE: &str = "$IIHSS,PORT1,-25.75,A*0B";

fn expected() -> Hss {
    Hss {
        measurement_point_id: Some("PORT1".into()),
        measurement: Some(-25.75),
        status: Some('A'),
    }
}

#[test]
fn hss_empty() {
    assert_eq!(Hss::parse(&[]), Hss::default());
    let encoded = Hss::default()
        .to_sentence("II")
        .expect("encode empty fields");
    let frame = parse_frame(&encoded).expect("parse empty frame");
    assert_eq!(Hss::parse(&frame.fields), Hss::default());
}

#[test]
fn hss_encode_roundtrip() {
    let original = expected();
    let encoded = original.to_sentence("II").expect("encode");
    assert_eq!(encoded.trim_end(), FIXTURE);
    let frame = parse_frame(&encoded).expect("parse encoded frame");
    assert_eq!(Hss::parse(&frame.fields), original);
}

#[test]
fn hss_values_synthetic() {
    let frame = parse_frame(FIXTURE).expect("fixture checksum");
    assert_eq!(frame.sentence_type, "HSS");
    assert_eq!(Hss::parse(&frame.fields), expected());
}
