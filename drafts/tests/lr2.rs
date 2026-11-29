use nmea_0183_rs::nmea::sentences::Lr2;
use nmea_0183_rs::{NmeaEncodable, parse_frame};

// Synthetic fixture based on IEC 61162-1:2024 §8.3.60.
const FIXTURE: &str = "$AILR2,6,003123456,02032024,120102.25,0545.25,S,07945.5,W,123.5,T,8.25,N*27";

fn expected() -> Lr2 {
    Lr2 {
        sequence: Some(6),
        responder_mmsi: Some("003123456".into()),
        date: Some("02032024".into()),
        time_utc: Some("120102.25".into()),
        latitude: Some(545.25),
        north_south: Some('S'),
        longitude: Some(7945.5),
        east_west: Some('W'),
        course_true_deg: Some(123.5),
        course_reference: Some('T'),
        speed_knots: Some(8.25),
        speed_unit: Some('N'),
    }
}

#[test]
fn lr2_empty() {
    assert_eq!(Lr2::parse(&[]), Lr2::default());
    let encoded = Lr2::default()
        .to_sentence("AI")
        .expect("encode empty fields");
    let frame = parse_frame(&encoded).expect("parse empty frame");
    assert_eq!(Lr2::parse(&frame.fields), Lr2::default());
}

#[test]
fn lr2_encode_roundtrip() {
    let original = expected();
    let encoded = original.to_sentence("AI").expect("encode");
    assert_eq!(encoded.trim_end(), FIXTURE);
    let frame = parse_frame(&encoded).expect("parse encoded frame");
    assert_eq!(Lr2::parse(&frame.fields), original);
}

#[test]
fn lr2_values_synthetic() {
    let frame = parse_frame(FIXTURE).expect("fixture checksum");
    assert_eq!(frame.sentence_type, "LR2");
    assert_eq!(Lr2::parse(&frame.fields), expected());
}

#[test]
fn lr2_position_unavailable_synthetic() {
    // Synthetic fixture based on IEC 61162-1:2024 §8.3.60.
    let fixture = "$AILR2,6,003123456,02032024,,,,,,,T,,N*39";
    let frame = parse_frame(fixture).expect("fixture checksum");
    let expected = Lr2 {
        sequence: Some(6),
        responder_mmsi: Some("003123456".into()),
        date: Some("02032024".into()),
        time_utc: None,
        latitude: None,
        north_south: None,
        longitude: None,
        east_west: None,
        course_true_deg: None,
        course_reference: Some('T'),
        speed_knots: None,
        speed_unit: Some('N'),
    };
    assert_eq!(Lr2::parse(&frame.fields), expected);
    let encoded = expected.to_sentence("AI").expect("encode");
    assert_eq!(encoded.trim_end(), fixture);
}
