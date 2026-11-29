use nmea_0183_rs::nmea::sentences::Lri;
use nmea_0183_rs::{NmeaEncodable, parse_frame};

// Synthetic fixture based on IEC 61162-1:2024 §8.3.63.
const FIXTURE: &str = "$AILRI,6,0,003123456,,5620.5,N,00410.5,E,5410.5,N,00110.5,W*7B";

fn expected() -> Lri {
    Lri {
        sequence: Some(6),
        control_flag: Some('0'),
        requestor_mmsi: Some("003123456".into()),
        destination_mmsi: None,
        northeast_latitude: Some(5620.5),
        northeast_north_south: Some('N'),
        northeast_longitude: Some(410.5),
        northeast_east_west: Some('E'),
        southwest_latitude: Some(5410.5),
        southwest_north_south: Some('N'),
        southwest_longitude: Some(110.5),
        southwest_east_west: Some('W'),
    }
}

#[test]
fn lri_empty() {
    assert_eq!(Lri::parse(&[]), Lri::default());
    let encoded = Lri::default()
        .to_sentence("AI")
        .expect("encode empty fields");
    let frame = parse_frame(&encoded).expect("parse empty frame");
    assert_eq!(Lri::parse(&frame.fields), Lri::default());
}

#[test]
fn lri_encode_roundtrip() {
    let original = expected();
    let encoded = original.to_sentence("AI").expect("encode");
    assert_eq!(encoded.trim_end(), FIXTURE);
    let frame = parse_frame(&encoded).expect("parse encoded frame");
    assert_eq!(Lri::parse(&frame.fields), original);
}

#[test]
fn lri_values_synthetic() {
    let frame = parse_frame(FIXTURE).expect("fixture checksum");
    assert_eq!(frame.sentence_type, "LRI");
    assert_eq!(Lri::parse(&frame.fields), expected());
}

#[test]
fn lri_addressed_station_synthetic() {
    // Synthetic fixture based on IEC 61162-1:2024 §8.3.63.
    let fixture = "$AILRI,6,0,003123456,000111222,,,,,,,,*5E";
    let frame = parse_frame(fixture).expect("fixture checksum");
    let expected = Lri {
        sequence: Some(6),
        control_flag: Some('0'),
        requestor_mmsi: Some("003123456".into()),
        destination_mmsi: Some("000111222".into()),
        northeast_latitude: None,
        northeast_north_south: None,
        northeast_longitude: None,
        northeast_east_west: None,
        southwest_latitude: None,
        southwest_north_south: None,
        southwest_longitude: None,
        southwest_east_west: None,
    };
    assert_eq!(Lri::parse(&frame.fields), expected);
    let encoded = expected.to_sentence("AI").expect("encode");
    assert_eq!(encoded.trim_end(), fixture);
}
