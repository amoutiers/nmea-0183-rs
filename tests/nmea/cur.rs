#![cfg(feature = "cur")]

use nmea_0183_rs::nmea::sentences::Cur;
use nmea_0183_rs::{NmeaSentence, parse_frame};

// Aanderaa TD 303 SeaGuardII Platform Operating Manual, p. 48, §5.4.
const FIXTURE: &str = "$WICUR,A,0,0,0.000000,295.695587,T,5.222386,0.000000,0.000000,T,B*6F";

#[test]
fn dispatch() {
    let frame = parse_frame(FIXTURE).expect("fixture checksum");
    assert_eq!(
        NmeaSentence::parse(&frame),
        NmeaSentence::Cur(Cur::parse(&frame.fields))
    );
}

#[test]
fn decode_encode() {
    let frame = parse_frame(FIXTURE).expect("fixture checksum");
    let original = NmeaSentence::parse(&frame);
    let encoded = original.to_sentence("WI").expect("encode CUR");
    let frame = parse_frame(&encoded).expect("decode encoded CUR");
    assert_eq!(NmeaSentence::parse(&frame), original);
}

#[test]
fn roundtrip() {
    let original = NmeaSentence::Cur(Cur {
        speed: Some(2.5),
        ..Cur::default()
    });
    let encoded = original.to_sentence("WI").expect("encode CUR");
    let frame = parse_frame(&encoded).expect("decode encoded CUR");
    assert_eq!(NmeaSentence::parse(&frame), original);
}
