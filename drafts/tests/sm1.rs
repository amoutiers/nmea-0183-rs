use nmea_0183_rs::nmea::sentences::Sm1;
use nmea_0183_rs::{NmeaEncodable, parse_frame};

// Synthetic fixture based on IEC 61162-1:2024 §8.3.92.
const FIXTURE: &str = "$CRSM1,A,1234,010345,007,2,1,31,00,2024,03,02,07,05,04*4D";

fn expected() -> Sm1 {
    Sm1 {
        status: Some('A'),
        message_number: Some(1234),
        les_sequence: Some(10345),
        les_id: Some(7),
        ocean_region: Some(2),
        priority: Some(1),
        service: Some(31),
        presentation: Some(0),
        year: Some(2024),
        month: Some(3),
        day: Some(2),
        hour: Some(7),
        minute: Some(5),
        address: Some(4),
    }
}

#[test]
fn sm1_empty() {
    assert_eq!(Sm1::parse(&[]), Sm1::default());
    let encoded = Sm1::default()
        .to_sentence("CR")
        .expect("encode empty fields");
    let frame = parse_frame(&encoded).expect("parse empty frame");
    assert_eq!(Sm1::parse(&frame.fields), Sm1::default());
}

#[test]
fn sm1_encode_roundtrip() {
    let original = expected();
    let encoded = original.to_sentence("CR").expect("encode");
    assert_eq!(encoded.trim_end(), FIXTURE);
    let frame = parse_frame(&encoded).expect("parse encoded frame");
    assert_eq!(Sm1::parse(&frame.fields), original);
}

#[test]
fn sm1_values_synthetic() {
    let frame = parse_frame(FIXTURE).expect("fixture checksum");
    assert_eq!(frame.sentence_type, "SM1");
    assert_eq!(Sm1::parse(&frame.fields), expected());
}
