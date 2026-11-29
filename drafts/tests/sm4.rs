use nmea_0183_rs::nmea::sentences::Sm4;
use nmea_0183_rs::{NmeaEncodable, parse_frame};

// Synthetic fixture based on IEC 61162-1:2024 §8.3.95.
const FIXTURE: &str =
    "$CRSM4,A,1234,010345,007,2,1,04,00,2024,03,02,07,05,6000,N,01000,W,30,025*7C";

fn expected() -> Sm4 {
    Sm4 {
        status: Some('A'),
        message_number: Some(1234),
        les_sequence: Some(10345),
        les_id: Some(7),
        ocean_region: Some(2),
        priority: Some(1),
        service: Some(4),
        presentation: Some(0),
        year: Some(2024),
        month: Some(3),
        day: Some(2),
        hour: Some(7),
        minute: Some(5),
        southwest_latitude_deg: Some(60),
        north_south: Some('N'),
        southwest_longitude_deg: Some(10),
        east_west: Some('W'),
        north_extent_deg: Some(30),
        east_extent_deg: Some(25),
    }
}

#[test]
fn sm4_empty() {
    assert_eq!(Sm4::parse(&[]), Sm4::default());
    let encoded = Sm4::default()
        .to_sentence("CR")
        .expect("encode empty fields");
    let frame = parse_frame(&encoded).expect("parse empty frame");
    assert_eq!(Sm4::parse(&frame.fields), Sm4::default());
}

#[test]
fn sm4_encode_roundtrip() {
    let original = expected();
    let encoded = original.to_sentence("CR").expect("encode");
    assert_eq!(encoded.trim_end(), FIXTURE);
    let frame = parse_frame(&encoded).expect("parse encoded frame");
    assert_eq!(Sm4::parse(&frame.fields), original);
}

#[test]
fn sm4_values_synthetic() {
    let frame = parse_frame(FIXTURE).expect("fixture checksum");
    assert_eq!(frame.sentence_type, "SM4");
    assert_eq!(Sm4::parse(&frame.fields), expected());
}

#[test]
fn sm4_partial_address_synthetic() {
    // Synthetic fixture based on IEC 61162-1:2024 §8.3.95.
    let fixture = "$CRSM4,V,1234,010345,007,2,1,04,00,2024,03,02,07,05,,,01000,W,,025*20";
    let frame = parse_frame(fixture).expect("fixture checksum");
    let expected = Sm4 {
        status: Some('V'),
        message_number: Some(1234),
        les_sequence: Some(10345),
        les_id: Some(7),
        ocean_region: Some(2),
        priority: Some(1),
        service: Some(4),
        presentation: Some(0),
        year: Some(2024),
        month: Some(3),
        day: Some(2),
        hour: Some(7),
        minute: Some(5),
        southwest_latitude_deg: None,
        north_south: None,
        southwest_longitude_deg: Some(10),
        east_west: Some('W'),
        north_extent_deg: None,
        east_extent_deg: Some(25),
    };
    assert_eq!(Sm4::parse(&frame.fields), expected);
    let encoded = expected.to_sentence("CR").expect("encode");
    assert_eq!(encoded.trim_end(), fixture);
}

#[test]
fn sm4_minutes_in_whole_degree_coordinate_synthetic() {
    // Synthetic fixture based on IEC 61162-1:2024 §8.3.95.
    let fixture = "$CRSM4,V,1234,010345,007,2,1,04,00,2024,03,02,07,05,6030,N,01030,W,30,025*6B";
    let frame = parse_frame(fixture).expect("fixture checksum");
    let expected = Sm4 {
        status: Some('V'),
        message_number: Some(1234),
        les_sequence: Some(10345),
        les_id: Some(7),
        ocean_region: Some(2),
        priority: Some(1),
        service: Some(4),
        presentation: Some(0),
        year: Some(2024),
        month: Some(3),
        day: Some(2),
        hour: Some(7),
        minute: Some(5),
        southwest_latitude_deg: None,
        north_south: Some('N'),
        southwest_longitude_deg: None,
        east_west: Some('W'),
        north_extent_deg: Some(30),
        east_extent_deg: Some(25),
    };
    assert_eq!(Sm4::parse(&frame.fields), expected);
}

#[test]
fn sm4_rejects_out_of_range_corner() {
    for (latitude, longitude) in [(91, 10), (60, 181)] {
        let invalid = Sm4 {
            southwest_latitude_deg: Some(latitude),
            southwest_longitude_deg: Some(longitude),
            ..expected()
        };
        assert_eq!(
            invalid.encode(),
            Err(nmea_0183_rs::EncodeError::InvalidCoordinate)
        );
    }
}

#[test]
fn sm4_accepts_coordinate_limits() {
    let area = Sm4 {
        southwest_latitude_deg: Some(90),
        southwest_longitude_deg: Some(180),
        ..Sm4::default()
    };
    let fields = area.encode().expect("encode coordinate limits");
    assert_eq!((&fields[13][..], &fields[15][..]), ("9000", "18000"));
    assert_eq!(
        Sm4::parse(&fields.iter().map(String::as_str).collect::<Vec<_>>()),
        area
    );
}
