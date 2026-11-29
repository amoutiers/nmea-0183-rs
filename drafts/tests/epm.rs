use nmea_0183_rs::nmea::sentences::Epm;
use nmea_0183_rs::{NmeaEncodable, parse_frame};

// Published example IEC 61162-1:2024 §8.3.32.
const FIXTURE: &str =
    "$EIEPM,02,01,98,C,AI,503123450,1234,This-is-an-example-of-a-long-parameter*53";

fn expected() -> Epm {
    Epm {
        total_sentences: Some(2),
        sentence_number: Some(1),
        message_id: Some(98),
        status: Some('C'),
        equipment_type: Some("AI".into()),
        equipment_id: Some("503123450".into()),
        property_id: Some(1234),
        value_fragment: Some("This-is-an-example-of-a-long-parameter".into()),
    }
}

#[test]
fn epm_empty() {
    assert_eq!(Epm::parse(&[]), Epm::default());
    let encoded = Epm::default()
        .to_sentence("EI")
        .expect("encode empty fields");
    let frame = parse_frame(&encoded).expect("parse empty frame");
    assert_eq!(Epm::parse(&frame.fields), Epm::default());
}

#[test]
fn epm_encode_roundtrip() {
    let original = expected();
    let encoded = original.to_sentence("EI").expect("encode");
    assert_eq!(encoded.trim_end(), FIXTURE);
    let frame = parse_frame(&encoded).expect("parse encoded frame");
    assert_eq!(Epm::parse(&frame.fields), original);
}

#[test]
fn epm_values_iec_example() {
    let frame = parse_frame(FIXTURE).expect("fixture checksum");
    assert_eq!(frame.sentence_type, "EPM");
    assert_eq!(Epm::parse(&frame.fields), expected());
}

#[test]
fn epm_second_fragment_iec_example() {
    // Example from IEC 61162-1:2024 §8.3.32.
    let fixture = "$EIEPM,02,02,98,C,AI,503123450,1234,-which-continues-over-multiple-messages*09";
    let frame = parse_frame(fixture).expect("fixture checksum");
    let expected = Epm {
        total_sentences: Some(2),
        sentence_number: Some(2),
        message_id: Some(98),
        status: Some('C'),
        equipment_type: Some("AI".into()),
        equipment_id: Some("503123450".into()),
        property_id: Some(1234),
        value_fragment: Some("-which-continues-over-multiple-messages".into()),
    };
    assert_eq!(Epm::parse(&frame.fields), expected);
    let encoded = expected.to_sentence("EI").expect("encode");
    assert_eq!(encoded.trim_end(), fixture);
}

#[test]
fn epm_escaped_fragment_synthetic() {
    // Synthetic fixture based on IEC 61162-1:2024 §8.3.32.
    let fixture = "$EIEPM,01,01,07,R,AI,,1234,a^2Cb^2Ac*6F";
    let frame = parse_frame(fixture).expect("fixture checksum");
    let expected = Epm {
        total_sentences: Some(1),
        sentence_number: Some(1),
        message_id: Some(7),
        status: Some('R'),
        equipment_type: Some("AI".into()),
        equipment_id: None,
        property_id: Some(1234),
        value_fragment: Some("a^2Cb^2Ac".into()),
    };
    assert_eq!(Epm::parse(&frame.fields), expected);
    let encoded = expected.to_sentence("EI").expect("encode");
    assert_eq!(encoded.trim_end(), fixture);
}
