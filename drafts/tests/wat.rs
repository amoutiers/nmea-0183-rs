use nmea_0183_rs::nmea::sentences::Wat;
use nmea_0183_rs::{NmeaEncodable, parse_frame};

// Synthetic fixture based on IEC 61162-1:2024 §8.3.123.
const FIXTURE: &str = "$WLWAT,E,120102.25,BI,01,02,003,H,N,Bilge 3*72";

fn expected() -> Wat {
    Wat {
        message_type: Some('E'),
        time_utc: Some("120102.25".into()),
        system: Some("BI".into()),
        location1: Some("01".into()),
        location2: Some("02".into()),
        point_or_count: Some(3),
        alarm_condition: Some('H'),
        override_setting: Some('N'),
        description: Some("Bilge 3".into()),
    }
}

#[test]
fn wat_empty() {
    assert_eq!(Wat::parse(&[]), Wat::default());
    let encoded = Wat::default()
        .to_sentence("WL")
        .expect("encode empty fields");
    let frame = parse_frame(&encoded).expect("parse empty frame");
    assert_eq!(Wat::parse(&frame.fields), Wat::default());
}

#[test]
fn wat_encode_roundtrip() {
    let original = expected();
    let encoded = original.to_sentence("WL").expect("encode");
    assert_eq!(encoded.trim_end(), FIXTURE);
    let frame = parse_frame(&encoded).expect("parse encoded frame");
    assert_eq!(Wat::parse(&frame.fields), original);
}

#[test]
fn wat_values_synthetic() {
    let frame = parse_frame(FIXTURE).expect("fixture checksum");
    assert_eq!(frame.sentence_type, "WAT");
    assert_eq!(Wat::parse(&frame.fields), expected());
}

#[test]
fn wat_system_fault_synthetic() {
    // Synthetic fixture based on IEC 61162-1:2024 §8.3.123.
    let fixture = "$WLWAT,F,,WL,01,,,,,Sensor bus*5B";
    let frame = parse_frame(fixture).expect("fixture checksum");
    let expected = Wat {
        message_type: Some('F'),
        time_utc: None,
        system: Some("WL".into()),
        location1: Some("01".into()),
        location2: None,
        point_or_count: None,
        alarm_condition: None,
        override_setting: None,
        description: Some("Sensor bus".into()),
    };
    assert_eq!(Wat::parse(&frame.fields), expected);
    let encoded = expected.to_sentence("WL").expect("encode");
    assert_eq!(encoded.trim_end(), fixture);
}
