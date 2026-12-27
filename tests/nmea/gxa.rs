#![cfg(feature = "gxa")]

use nmea_0183_rs::nmea::Gxa;
use nmea_0183_rs::{NmeaSentence, parse_frame, parse_frame_into};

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
fn decode_encode() {
    let frame = parse_frame(FIXTURE).expect("fixture checksum");
    let decoded = NmeaSentence::parse(&frame);
    let mut out = String::with_capacity(82);
    out.push_str("previous sentence");
    decoded
        .to_sentence_into("TR", &mut out)
        .expect("encode into buffer");
    assert_eq!(out.strip_suffix("\r\n"), Some(FIXTURE));
    let frame = parse_frame(&out).expect("encoded frame checksum");
    assert_eq!(NmeaSentence::parse(&frame), decoded);
}

#[test]
fn dispatch() {
    let expected = NmeaSentence::Gxa(expected());
    let frame = parse_frame(FIXTURE).expect("fixture checksum");
    let mut fields = Vec::with_capacity(frame.fields.len());
    let borrowed = parse_frame_into(FIXTURE, &mut fields).expect("borrowed frame");
    assert_eq!(NmeaSentence::parse(&frame), expected);
    assert_eq!(NmeaSentence::parse_ref(borrowed), expected);
}

#[test]
fn roundtrip() {
    let original = NmeaSentence::Gxa(expected());
    let encoded = original.to_sentence("TR").expect("encode frame");
    let frame = parse_frame(&encoded).expect("encoded frame checksum");
    assert_eq!(NmeaSentence::parse(&frame), original);
}
