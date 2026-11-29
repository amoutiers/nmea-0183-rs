use nmea_0183_rs::nmea::sentences::Sm3;
use nmea_0183_rs::{EncodeError, NmeaEncodable, parse_frame};

// Synthetic frame with the circular address example in IEC 61162-1:2024 §8.3.94.
const FIXTURE: &str = "$CSSM3,A,123456,005213,798,0,3,14,00,2012,04,05,14,30,5600,N,03400,W,035*53";

#[test]
fn sm3_values_iec_address_synthetic() {
    let frame = parse_frame(FIXTURE).expect("fixture checksum");
    let expected = Sm3 {
        status: Some('A'),
        message_number: Some(123456),
        les_sequence: Some(5213),
        les_id: Some(798),
        ocean_region: Some(0),
        priority: Some(3),
        service: Some(14),
        presentation: Some(0),
        year: Some(2012),
        month: Some(4),
        day: Some(5),
        hour: Some(14),
        minute: Some(30),
        latitude_deg: Some(56),
        north_south: Some('N'),
        longitude_deg: Some(34),
        east_west: Some('W'),
        radius_nm: Some(35),
    };
    assert_eq!(Sm3::parse(&frame.fields), expected);
    let encoded = expected.to_sentence("CS").expect("encode");
    assert_eq!(encoded.trim_end(), FIXTURE);
}

#[test]
fn sm3_rejects_nonzero_minutes() {
    let sm3 = Sm3::parse(&[
        "V", "123456", "", "", "0", "1", "24", "00", "2012", "04", "05", "14", "30", "5610", "N",
        "03410", "W", "035",
    ]);
    assert_eq!(sm3.latitude_deg, None);
    assert_eq!(sm3.longitude_deg, None);
    assert_eq!(sm3.radius_nm, Some(35));
}

#[test]
fn sm3_rejects_out_of_range_center() {
    for (latitude_deg, longitude_deg) in [(91, 34), (56, 181)] {
        let sm3 = Sm3 {
            latitude_deg: Some(latitude_deg),
            longitude_deg: Some(longitude_deg),
            ..Sm3::default()
        };
        assert_eq!(sm3.encode(), Err(EncodeError::InvalidCoordinate));
    }
}

#[test]
fn sm3_accepts_coordinate_limits() {
    let area = Sm3 {
        latitude_deg: Some(90),
        longitude_deg: Some(180),
        ..Sm3::default()
    };
    let fields = area.encode().expect("encode coordinate limits");
    assert_eq!((&fields[13][..], &fields[15][..]), ("9000", "18000"));
    assert_eq!(
        Sm3::parse(&fields.iter().map(String::as_str).collect::<Vec<_>>()),
        area
    );
}
