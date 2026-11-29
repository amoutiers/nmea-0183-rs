use nmea_0183_rs::nmea::sentences::Rrt;
use nmea_0183_rs::{NmeaEncodable, parse_frame};

// Synthetic fixture based on IEC 61162-1:2024 §8.3.85.
const FIXTURE: &str = "$ECRRT,M,Test route,1.2,WP05,A,P*4E";

fn expected() -> Rrt {
    Rrt {
        transfer_type: Some('M'),
        route_name: Some("Test route".into()),
        route_version: Some("1.2".into()),
        current_waypoint_id: Some("WP05".into()),
        file_transfer_status: Some('A'),
        application_status: Some('P'),
    }
}

#[test]
fn rrt_empty() {
    assert_eq!(Rrt::parse(&[]), Rrt::default());
    let encoded = Rrt::default()
        .to_sentence("EC")
        .expect("encode empty fields");
    let frame = parse_frame(&encoded).expect("parse empty frame");
    assert_eq!(Rrt::parse(&frame.fields), Rrt::default());
}

#[test]
fn rrt_encode_roundtrip() {
    let original = expected();
    let encoded = original.to_sentence("EC").expect("encode");
    assert_eq!(encoded.trim_end(), FIXTURE);
    let frame = parse_frame(&encoded).expect("parse encoded frame");
    assert_eq!(Rrt::parse(&frame.fields), original);
}

#[test]
fn rrt_values_synthetic() {
    let frame = parse_frame(FIXTURE).expect("fixture checksum");
    assert_eq!(frame.sentence_type, "RRT");
    assert_eq!(Rrt::parse(&frame.fields), expected());
}

#[test]
fn rrt_no_monitored_route_iec_example() {
    // Example from IEC 61162-1:2024 §8.3.85.
    let fixture = "$ECRRT,M,,,,,*1F";
    let frame = parse_frame(fixture).expect("fixture checksum");
    let expected = Rrt {
        transfer_type: Some('M'),
        route_name: None,
        route_version: None,
        current_waypoint_id: None,
        file_transfer_status: None,
        application_status: None,
    };
    assert_eq!(Rrt::parse(&frame.fields), expected);
    let encoded = expected.to_sentence("EC").expect("encode");
    assert_eq!(encoded.trim_end(), fixture);
}

#[test]
fn rrt_query_synthetic() {
    // Synthetic fixture based on IEC 61162-1:2024 §8.3.85.
    let fixture = "$ECRRT,Q,,,,,*03";
    let frame = parse_frame(fixture).expect("fixture checksum");
    let expected = Rrt {
        transfer_type: Some('Q'),
        route_name: None,
        route_version: None,
        current_waypoint_id: None,
        file_transfer_status: None,
        application_status: None,
    };
    assert_eq!(Rrt::parse(&frame.fields), expected);
    let encoded = expected.to_sentence("EC").expect("encode");
    assert_eq!(encoded.trim_end(), fixture);
}
