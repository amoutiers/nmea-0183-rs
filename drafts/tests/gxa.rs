use nmea_0183_rs::nmea::sentences::Gxa;
use nmea_0183_rs::{NmeaEncodable, parse_frame};

// Synthetic fixture based on NMEA 0183 Sentences Not Recommended for New Designs (2008), p. 5.
const FIXTURE: &str = "$TRGXA,120102.25,0545.25,S,07945.5,W,BUOY1,6*56";

fn expected() -> Gxa {
    Gxa {
        time_utc: Some("120102.25".into()),
        latitude: Some(545.25),
        north_south: Some('S'),
        longitude: Some(7945.5),
        east_west: Some('W'),
        waypoint_id: Some("BUOY1".into()),
        satellite_number: Some(6),
    }
}

#[test]
fn gxa_empty() {
    assert_eq!(Gxa::parse(&[]), Gxa::default());
    let encoded = Gxa::default()
        .to_sentence("TR")
        .expect("encode empty fields");
    let frame = parse_frame(&encoded).expect("parse empty frame");
    assert_eq!(Gxa::parse(&frame.fields), Gxa::default());
}

#[test]
fn gxa_encode_roundtrip() {
    let original = expected();
    let encoded = original.to_sentence("TR").expect("encode");
    assert_eq!(encoded.trim_end(), FIXTURE);
    let frame = parse_frame(&encoded).expect("parse encoded frame");
    assert_eq!(Gxa::parse(&frame.fields), original);
}

#[test]
fn gxa_values_synthetic() {
    let frame = parse_frame(FIXTURE).expect("fixture checksum");
    assert_eq!(frame.sentence_type, "GXA");
    assert_eq!(Gxa::parse(&frame.fields), expected());
}
