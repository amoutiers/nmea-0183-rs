use nmea_0183_rs::nmea::sentences::Pos;
use nmea_0183_rs::{NmeaEncodable, parse_frame};

// Synthetic fixture based on IEC 61162-1:2024 §8.3.76.
const FIXTURE: &str = "$GPPOS,GP,00,A,-2.5,120.25,15.5,A,18.5,141.25,R*10";

fn expected() -> Pos {
    Pos {
        equipment_type: Some("GP".into()),
        equipment_number: Some(0),
        position_status: Some('A'),
        x_m: Some(-2.5),
        y_m: Some(120.25),
        z_m: Some(15.5),
        dimensions_status: Some('A'),
        width_m: Some(18.5),
        length_m: Some(141.25),
        status: Some('R'),
    }
}

#[test]
fn pos_empty() {
    assert_eq!(Pos::parse(&[]), Pos::default());
    let encoded = Pos::default()
        .to_sentence("GP")
        .expect("encode empty fields");
    let frame = parse_frame(&encoded).expect("parse empty frame");
    assert_eq!(Pos::parse(&frame.fields), Pos::default());
}

#[test]
fn pos_encode_roundtrip() {
    let original = expected();
    let encoded = original.to_sentence("GP").expect("encode");
    assert_eq!(encoded.trim_end(), FIXTURE);
    let frame = parse_frame(&encoded).expect("parse encoded frame");
    assert_eq!(Pos::parse(&frame.fields), original);
}

#[test]
fn pos_values_synthetic() {
    let frame = parse_frame(FIXTURE).expect("fixture checksum");
    assert_eq!(frame.sentence_type, "POS");
    assert_eq!(Pos::parse(&frame.fields), expected());
}
