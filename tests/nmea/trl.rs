#![cfg(feature = "trl")]

use nmea_0183_rs::nmea::Trl;
use nmea_0183_rs::{NmeaSentence, parse_frame, parse_frame_into};

// Fixture published in TÜV SÜD's Ocean Signal Class A report, page 28:
// https://device.report/m/99fb76110111076f2db1da73026b991c2eb919d5296ac12a27d35cb386d4c937_doc
const FIXTURE: &str = "$AITRL,10,2,2,12122019,153000,12122019,155100,1*75";

#[test]
fn decode_encode() {
    let frame = parse_frame(FIXTURE).expect("fixture checksum");
    let decoded = NmeaSentence::parse(&frame);
    let mut encoded = String::from("previous frame");
    decoded
        .to_sentence_into("AI", &mut encoded)
        .expect("encode");
    assert_eq!(encoded.trim_end(), FIXTURE);
    let frame = parse_frame(&encoded).expect("encoded frame checksum");
    assert_eq!(NmeaSentence::parse(&frame), decoded);
}

#[test]
fn dispatch() {
    let frame = parse_frame(FIXTURE).expect("fixture checksum");
    let expected = NmeaSentence::Trl(Trl::parse(&frame.fields));
    let mut fields = Vec::new();
    let borrowed = parse_frame_into(FIXTURE, &mut fields).expect("borrowed frame");
    assert_eq!(NmeaSentence::parse(&frame), expected);
    assert_eq!(NmeaSentence::parse_ref(borrowed), expected);
}

#[test]
fn trl_values_ocean_signal() {
    let frame = parse_frame(FIXTURE).expect("valid TÜV/Ocean Signal TRL frame");
    let trl = Trl::parse(&frame.fields);

    assert_eq!(trl.total_log_entries, Some(10));
    assert_eq!(trl.log_entry_number, Some(2));
    assert_eq!(trl.sequence_id.as_deref(), Some("2"));
    assert_eq!(trl.switch_off_date.as_deref(), Some("12122019"));
    assert_eq!(trl.switch_off_time.as_deref(), Some("153000"));
    assert_eq!(trl.switch_on_date.as_deref(), Some("12122019"));
    assert_eq!(trl.switch_on_time.as_deref(), Some("155100"));
    assert_eq!(trl.reason_code, Some(1));
}

#[test]
fn roundtrip() {
    let original = NmeaSentence::Trl(Trl {
        sequence_id: Some("01".into()),
        switch_on_time: Some("010203".into()),
        reason_code: Some(2),
        ..Default::default()
    });
    let encoded = original.to_sentence("AI").expect("encode");
    let frame = parse_frame(&encoded).expect("encoded frame checksum");
    assert_eq!(NmeaSentence::parse(&frame), original);
}
