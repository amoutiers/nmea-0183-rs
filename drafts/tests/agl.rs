use nmea_0183_rs::nmea::sentences::{Agl, AglEntry};
use nmea_0183_rs::{NmeaEncodable, parse_frame};

// Synthetic fixture based on IEC 61162-1:2024 §8.3.9.
const FIXTURE: &str = "$IIAGL,01,01,08,BAM1,ABC,1001,0,,DEF,2002,3*15";

fn expected() -> Agl {
    Agl {
        total_sentences: Some(1),
        sentence_number: Some(1),
        message_id: Some(8),
        entries: vec![
            AglEntry {
                source_sfi: Some("BAM1".into()),
                manufacturer: Some("ABC".into()),
                alert_id: Some(1001),
                instance: Some(0),
            },
            AglEntry {
                source_sfi: None,
                manufacturer: Some("DEF".into()),
                alert_id: Some(2002),
                instance: Some(3),
            },
        ],
    }
}

#[test]
fn agl_empty() {
    assert_eq!(Agl::parse(&[]), Agl::default());
    let encoded = Agl::default()
        .to_sentence("II")
        .expect("encode empty fields");
    let frame = parse_frame(&encoded).expect("parse empty frame");
    assert_eq!(Agl::parse(&frame.fields), Agl::default());
}

#[test]
fn agl_encode_roundtrip() {
    let original = expected();
    let encoded = original.to_sentence("II").expect("encode");
    assert_eq!(encoded.trim_end(), FIXTURE);
    let frame = parse_frame(&encoded).expect("parse encoded frame");
    assert_eq!(Agl::parse(&frame.fields), original);
}

#[test]
fn agl_values_synthetic() {
    let frame = parse_frame(FIXTURE).expect("fixture checksum");
    assert_eq!(frame.sentence_type, "AGL");
    assert_eq!(Agl::parse(&frame.fields), expected());
}

#[test]
fn agl_partial_entry_synthetic() {
    // Synthetic fixture based on IEC 61162-1:2024 §8.3.9.
    let fixture = "$IIAGL,02,02,08,,DEF,2002*05";
    let frame = parse_frame(fixture).expect("fixture checksum");
    let expected = Agl {
        total_sentences: Some(2),
        sentence_number: Some(2),
        message_id: Some(8),
        entries: vec![AglEntry {
            source_sfi: None,
            manufacturer: Some("DEF".into()),
            alert_id: Some(2002),
            instance: None,
        }],
    };
    assert_eq!(Agl::parse(&frame.fields), expected);
    let encoded = expected.to_sentence("II").expect("encode");
    let frame = parse_frame(&encoded).expect("parse padded group");
    assert_eq!(Agl::parse(&frame.fields), expected);
}
