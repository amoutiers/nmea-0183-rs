use nmea_0183_rs::nmea::sentences::{Sel, SelSelection};
use nmea_0183_rs::{NmeaEncodable, parse_frame};

// Synthetic fixture based on IEC 61162-1:2024 §8.3.89.
const FIXTURE: &str = "$INSEL,POS,GNSS1,SOG,,HEA,GYRO2*0F";

fn expected() -> Sel {
    Sel {
        selections: vec![
            SelSelection {
                data_id: Some("POS".into()),
                sensor_sfi: Some("GNSS1".into()),
            },
            SelSelection {
                data_id: Some("SOG".into()),
                sensor_sfi: None,
            },
            SelSelection {
                data_id: Some("HEA".into()),
                sensor_sfi: Some("GYRO2".into()),
            },
        ],
    }
}

#[test]
fn sel_empty() {
    assert_eq!(Sel::parse(&[]), Sel::default());
    let encoded = Sel::default()
        .to_sentence("IN")
        .expect("encode empty fields");
    let frame = parse_frame(&encoded).expect("parse empty frame");
    assert_eq!(Sel::parse(&frame.fields), Sel::default());
}

#[test]
fn sel_encode_roundtrip() {
    let original = expected();
    let encoded = original.to_sentence("IN").expect("encode");
    assert_eq!(encoded.trim_end(), FIXTURE);
    let frame = parse_frame(&encoded).expect("parse encoded frame");
    assert_eq!(Sel::parse(&frame.fields), original);
}

#[test]
fn sel_values_synthetic() {
    let frame = parse_frame(FIXTURE).expect("fixture checksum");
    assert_eq!(frame.sentence_type, "SEL");
    assert_eq!(Sel::parse(&frame.fields), expected());
}

#[test]
fn sel_partial_selection_synthetic() {
    // Synthetic fixture based on IEC 61162-1:2024 §8.3.89.
    let fixture = "$INSEL,POS,GNSS1,HEA*49";
    let frame = parse_frame(fixture).expect("fixture checksum");
    let expected = Sel {
        selections: vec![
            SelSelection {
                data_id: Some("POS".into()),
                sensor_sfi: Some("GNSS1".into()),
            },
            SelSelection {
                data_id: Some("HEA".into()),
                sensor_sfi: None,
            },
        ],
    };
    assert_eq!(Sel::parse(&frame.fields), expected);
    let encoded = expected.to_sentence("IN").expect("encode");
    let frame = parse_frame(&encoded).expect("parse padded group");
    assert_eq!(Sel::parse(&frame.fields), expected);
}
