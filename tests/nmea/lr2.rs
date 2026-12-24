#![cfg(feature = "lr2")]

use nmea_0183_rs::nmea::Lr2;
use nmea_0183_rs::{NmeaSentence, parse_frame, parse_frame_into};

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
fn dispatch() {
    let expected = NmeaSentence::Lr2(expected());
    let frame = parse_frame(FIXTURE).expect("fixture checksum");
    let mut fields = Vec::with_capacity(frame.fields.len());
    let borrowed = parse_frame_into(FIXTURE, &mut fields).expect("borrowed frame");
    assert_eq!(NmeaSentence::parse(&frame), expected);
    assert_eq!(NmeaSentence::parse_ref(borrowed), expected);
}

#[test]
fn decode_encode() {
    let frame = parse_frame(FIXTURE).expect("fixture checksum");
    let decoded = NmeaSentence::parse(&frame);
    let mut out = String::with_capacity(82);
    out.push_str("previous frame");
    decoded
        .to_sentence_into("AI", &mut out)
        .expect("encode into buffer");
    assert_eq!(out.trim_end(), FIXTURE);
    assert!(out.ends_with("\r\n"));
    let frame = parse_frame(&out).expect("encoded frame checksum");
    assert_eq!(NmeaSentence::parse(&frame), decoded);
}

#[test]
fn roundtrip() {
    let original = NmeaSentence::Lr2(expected());
    let encoded = original.to_sentence("AI").expect("encode");
    let frame = parse_frame(&encoded).expect("encoded frame checksum");
    assert_eq!(NmeaSentence::parse(&frame), original);
}
