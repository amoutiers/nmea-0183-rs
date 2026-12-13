#![cfg(feature = "dcn")]

use nmea_0183_rs::nmea::sentences::Dcn;
use nmea_0183_rs::{NmeaSentence, parse_frame};

// Synthetic fixture based on IEC 61162-1:2007, p. 37.
const FIXTURE: &str = "$DEDCN,04,1A,12.5,A,2B,13.25,V,3C,14.75,A,V,A,V,0.5,N,2*66";

#[test]
fn dispatch() {
    let frame = parse_frame(FIXTURE).expect("valid fixture checksum");
    assert_eq!(
        NmeaSentence::parse(&frame),
        NmeaSentence::Dcn(Dcn::parse(&frame.fields))
    );
}

#[test]
fn decode_encode() {
    let frame = parse_frame(FIXTURE).expect("valid fixture checksum");
    let original = NmeaSentence::parse(&frame);
    let encoded = original.to_sentence("DE").expect("encode DCN");
    assert_eq!(encoded.trim_end(), FIXTURE);
    let frame = parse_frame(&encoded).expect("decode encoded DCN");
    assert_eq!(NmeaSentence::parse(&frame), original);
}

#[test]
fn roundtrip() {
    let original = NmeaSentence::Dcn(Dcn {
        chain_id: Some(4),
        ..Dcn::default()
    });
    let encoded = original.to_sentence("DE").expect("encode DCN");
    let frame = parse_frame(&encoded).expect("decode encoded DCN");
    assert_eq!(NmeaSentence::parse(&frame), original);
}
