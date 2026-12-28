#![cfg(feature = "lr3")]

use nmea_0183_rs::nmea::Lr3;
use nmea_0183_rs::{NmeaSentence, parse_frame, parse_frame_into};

// Public fixture: Ocean Signal ATA100 IEC 61162-1 digital-interface test report,
// TUV SUD document 75936860-03 Issue 1, page 28,
// https://device.report/m/99fb76110111076f2db1da73026b991c2eb919d5296ac12a27d35cb386d4c937_doc
const FIXTURE: &str = "$AILR3,6,777888999,SOUTHAMPTON,111219,140000.00,8.0,52,50.0,10.0,52.0,90*40";

#[test]
fn decode_encode() {
    let frame = parse_frame(FIXTURE).expect("fixture checksum");
    let decoded = NmeaSentence::parse(&frame);
    let mut encoded = String::from("previous frame");
    decoded
        .to_sentence_into("AI", &mut encoded)
        .expect("encode");

    let frame = parse_frame(&encoded).expect("encoded frame checksum");
    assert_eq!(NmeaSentence::parse(&frame), decoded);
}

#[test]
fn dispatch() {
    let frame = parse_frame(FIXTURE).expect("fixture checksum");
    let expected = NmeaSentence::Lr3(Lr3::parse(&frame.fields));
    let mut fields = Vec::new();
    let borrowed = parse_frame_into(FIXTURE, &mut fields).expect("borrowed frame");
    assert_eq!(NmeaSentence::parse(&frame), expected);
    assert_eq!(NmeaSentence::parse_ref(borrowed), expected);
}

#[test]
fn lr3_values_ocean_signal() {
    let frame = parse_frame(FIXTURE).expect("valid Ocean Signal ATA100 LR3 frame");
    let lr3 = Lr3::parse(&frame.fields);

    assert_eq!(lr3.sequence.as_deref(), Some("6"));
    assert_eq!(lr3.mmsi.as_deref(), Some("777888999"));
    assert_eq!(lr3.destination.as_deref(), Some("SOUTHAMPTON"));
    assert_eq!(lr3.eta_date.as_deref(), Some("111219"));
    assert_eq!(lr3.eta_time.as_deref(), Some("140000.00"));
    assert!((lr3.draught.expect("draught") - 8.0).abs() < 1e-5);
    assert_eq!(lr3.ship_cargo_type.as_deref(), Some("52"));
    assert!((lr3.ship_length.expect("ship_length") - 50.0).abs() < 1e-5);
    assert!((lr3.ship_breadth.expect("ship_breadth") - 10.0).abs() < 1e-5);
    assert!((lr3.ship_type.expect("ship_type") - 52.0).abs() < 1e-5);
    assert_eq!(lr3.persons, Some(90));
}

#[test]
fn roundtrip() {
    let original = NmeaSentence::Lr3(Lr3 {
        mmsi: Some("003123456".into()),
        draught: Some(3.75),
        persons: Some(300),
        ..Default::default()
    });
    let encoded = original.to_sentence("AI").expect("encode");
    let frame = parse_frame(&encoded).expect("encoded frame checksum");
    assert_eq!(NmeaSentence::parse(&frame), original);
}
