use nmea_0183_rs::nmea::sentences::Sm2;
use nmea_0183_rs::{NmeaEncodable, parse_frame};

// Synthetic fixture based on IEC 61162-1:2024 §8.3.93.
const FIXTURE: &str = "$CRSM2,A,1234,010345,007,2,1,13,00,2024,03,02,07,05,04,A,B*4D";

fn expected() -> Sm2 {
    Sm2 {
        status: Some('A'),
        message_number: Some(1234),
        les_sequence: Some(10345),
        les_id: Some(7),
        ocean_region: Some(2),
        priority: Some(1),
        service: Some(13),
        presentation: Some(0),
        year: Some(2024),
        month: Some(3),
        day: Some(2),
        hour: Some(7),
        minute: Some(5),
        area_code: Some(4),
        coastal_area: Some('A'),
        coastal_subject: Some('B'),
    }
}

#[test]
fn sm2_empty() {
    assert_eq!(Sm2::parse(&[]), Sm2::default());
    let encoded = Sm2::default()
        .to_sentence("CR")
        .expect("encode empty fields");
    let frame = parse_frame(&encoded).expect("parse empty frame");
    assert_eq!(Sm2::parse(&frame.fields), Sm2::default());
}

#[test]
fn sm2_encode_roundtrip() {
    let original = expected();
    let encoded = original.to_sentence("CR").expect("encode");
    assert_eq!(encoded.trim_end(), FIXTURE);
    let frame = parse_frame(&encoded).expect("parse encoded frame");
    assert_eq!(Sm2::parse(&frame.fields), original);
}

#[test]
fn sm2_values_synthetic() {
    let frame = parse_frame(FIXTURE).expect("fixture checksum");
    assert_eq!(frame.sentence_type, "SM2");
    assert_eq!(Sm2::parse(&frame.fields), expected());
}
