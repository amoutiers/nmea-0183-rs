#![cfg(feature = "mla")]

use nmea_0183_rs::nmea::Mla;
use nmea_0183_rs::{NmeaSentence, parse_frame, parse_frame_into};

// Fixture published by NovAtel OEM7 GLMLA documentation:
// https://docs.novatel.com/OEM7/Content/Logs/GLMLA.htm
const FIXTURE: &str =
    "$GLMLA,23,01,65,0864,81,01f4,1e,96d9,0000,34bf42,129a60,0c37e8,001e0d,000,202*60";

#[test]
fn decode_encode() {
    let frame = parse_frame(FIXTURE).expect("fixture checksum");
    let decoded = NmeaSentence::parse(&frame);
    let mut encoded = String::from("previous frame");
    decoded
        .to_sentence_into("GL", &mut encoded)
        .expect("encode");
    assert_eq!(encoded.trim_end(), FIXTURE);
    let frame = parse_frame(&encoded).expect("encoded frame checksum");
    assert_eq!(NmeaSentence::parse(&frame), decoded);
}

#[test]
fn dispatch() {
    let frame = parse_frame(FIXTURE).expect("fixture checksum");
    let expected = NmeaSentence::Mla(Mla::parse(&frame.fields));
    let mut fields = Vec::new();
    let borrowed = parse_frame_into(FIXTURE, &mut fields).expect("borrowed frame");
    assert_eq!(NmeaSentence::parse(&frame), expected);
    assert_eq!(NmeaSentence::parse_ref(borrowed), expected);
}

#[test]
fn mla_values_novatel_oem7() {
    let frame = parse_frame(FIXTURE).expect("valid NovAtel OEM7 MLA frame");
    let mla = Mla::parse(&frame.fields);

    assert_eq!(mla.almanac_count, Some(23));
    assert_eq!(mla.almanac_number.as_deref(), Some("01"));
    assert_eq!(mla.slot, Some(65));
    assert_eq!(mla.calendar_day_count.as_deref(), Some("0864"));
    assert_eq!(mla.health_and_frequency.as_deref(), Some("81"));
    assert_eq!(mla.eccentricity.as_deref(), Some("01f4"));
    assert_eq!(mla.delta_t_dot.as_deref(), Some("1e"));
    assert_eq!(mla.argument_of_perigee.as_deref(), Some("96d9"));
    assert_eq!(mla.t_16_msb.as_deref(), Some("0000"));
    assert_eq!(mla.delta_t.as_deref(), Some("34bf42"));
    assert_eq!(mla.t_pi.as_deref(), Some("129a60"));
    assert_eq!(mla.longitude_of_ascending_node.as_deref(), Some("0c37e8"));
    assert_eq!(mla.delta_i.as_deref(), Some("001e0d"));
    assert_eq!(mla.t_12_lsb.as_deref(), Some("000"));
    assert_eq!(mla.time_scale_shift.as_deref(), Some("202"));
}

#[test]
fn roundtrip() {
    let original = NmeaSentence::Mla(Mla {
        slot: Some(66),
        eccentricity: Some("00af".into()),
        time_scale_shift: Some("001".into()),
        ..Default::default()
    });
    let encoded = original.to_sentence("GL").expect("encode");
    let frame = parse_frame(&encoded).expect("encoded frame checksum");
    assert_eq!(NmeaSentence::parse(&frame), original);
}
