use nmea_0183_rs::nmea::sentences::Trf;
use nmea_0183_rs::{NmeaEncodable, parse_frame};

// Synthetic fixture based on NMEA 0183 Sentences Not Recommended for New Designs (2008), p. 14.
const FIXTURE: &str = "$TRTRF,120102.25,020324,0545.25,S,07945.5,W,29.75,4,13,0.25,036,A*19";

fn expected() -> Trf {
    Trf {
        time_utc: Some("120102.25".into()),
        date: Some("020324".into()),
        latitude: Some(545.25),
        north_south: Some('S'),
        longitude: Some(7945.5),
        east_west: Some('W'),
        elevation_deg: Some(29.75),
        iterations: Some(4),
        doppler_intervals: Some(13),
        update_distance_nm: Some(0.25),
        satellite_id: Some(36),
        status: Some('A'),
    }
}

#[test]
fn trf_empty() {
    assert_eq!(Trf::parse(&[]), Trf::default());
    let encoded = Trf::default()
        .to_sentence("TR")
        .expect("encode empty fields");
    let frame = parse_frame(&encoded).expect("parse empty frame");
    assert_eq!(Trf::parse(&frame.fields), Trf::default());
}

#[test]
fn trf_encode_roundtrip() {
    let original = expected();
    let encoded = original.to_sentence("TR").expect("encode");
    assert_eq!(encoded.trim_end(), FIXTURE);
    let frame = parse_frame(&encoded).expect("parse encoded frame");
    assert_eq!(Trf::parse(&frame.fields), original);
}

#[test]
fn trf_values_synthetic() {
    let frame = parse_frame(FIXTURE).expect("fixture checksum");
    assert_eq!(frame.sentence_type, "TRF");
    assert_eq!(Trf::parse(&frame.fields), expected());
}
