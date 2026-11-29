use nmea_0183_rs::nmea::sentences::Akd;
use nmea_0183_rs::{NmeaEncodable, parse_frame};

// Synthetic fixture based on IEC 61162-1:2024 §8.3.11.
const FIXTURE: &str = "$FRAKD,120102.25,FR,OT,02,005,FR,CP,07*4B";

fn expected() -> Akd {
    Akd {
        time_utc: Some("120102.25".into()),
        alarm_system: Some("FR".into()),
        alarm_subsystem: Some("OT".into()),
        alarm_instance: Some(2),
        alarm_type: Some(5),
        acknowledging_system: Some("FR".into()),
        acknowledging_subsystem: Some("CP".into()),
        acknowledging_instance: Some(7),
    }
}

#[test]
fn akd_empty() {
    assert_eq!(Akd::parse(&[]), Akd::default());
    let encoded = Akd::default()
        .to_sentence("FR")
        .expect("encode empty fields");
    let frame = parse_frame(&encoded).expect("parse empty frame");
    assert_eq!(Akd::parse(&frame.fields), Akd::default());
}

#[test]
fn akd_encode_roundtrip() {
    let original = expected();
    let encoded = original.to_sentence("FR").expect("encode");
    assert_eq!(encoded.trim_end(), FIXTURE);
    let frame = parse_frame(&encoded).expect("parse encoded frame");
    assert_eq!(Akd::parse(&frame.fields), original);
}

#[test]
fn akd_values_synthetic() {
    let frame = parse_frame(FIXTURE).expect("fixture checksum");
    assert_eq!(frame.sentence_type, "AKD");
    assert_eq!(Akd::parse(&frame.fields), expected());
}

#[test]
fn akd_without_acknowledging_device_synthetic() {
    // Synthetic fixture based on IEC 61162-1:2024 §8.3.11.
    let fixture = "$FRAKD,,FR,OT,02,005,,,*62";
    let frame = parse_frame(fixture).expect("fixture checksum");
    let expected = Akd {
        time_utc: None,
        alarm_system: Some("FR".into()),
        alarm_subsystem: Some("OT".into()),
        alarm_instance: Some(2),
        alarm_type: Some(5),
        acknowledging_system: None,
        acknowledging_subsystem: None,
        acknowledging_instance: None,
    };
    assert_eq!(Akd::parse(&frame.fields), expected);
    let encoded = expected.to_sentence("FR").expect("encode");
    assert_eq!(encoded.trim_end(), fixture);
}
