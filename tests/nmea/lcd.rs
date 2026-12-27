#![cfg(feature = "lcd")]

use nmea_0183_rs::nmea::Lcd;
use nmea_0183_rs::{NmeaSentence, parse_frame, parse_frame_into};

// Fixture published in James Carroll, "Performance Analysis of an Integrated
// GPS/Loran-C Tracking System", ION AM 2005, Fig. 3, p. 4:
// https://www.loran.org/proceedings/Meeting2005/Session%207%20-%20eLoran%20Applications/Carroll_ILA34.pdf
const FIXTURE: &str = "$LCLCD,9610,129,071,,,115,071,136,030,106,-191,107,-412*61";

fn expected() -> Lcd {
    Lcd {
        gri: Some(9610),
        master_snr: Some(129),
        master_ecd: Some(71),
        secondary_2_snr: Some(115),
        secondary_2_ecd: Some(71),
        secondary_3_snr: Some(136),
        secondary_3_ecd: Some(30),
        secondary_4_snr: Some(106),
        secondary_4_ecd: Some(-191),
        secondary_5_snr: Some(107),
        secondary_5_ecd: Some(-412),
        ..Lcd::default()
    }
}

#[test]
fn decode_encode() {
    let frame = parse_frame(FIXTURE).expect("fixture checksum");
    let decoded = NmeaSentence::parse(&frame);
    let mut out = String::with_capacity(82);
    out.push_str("previous sentence");
    decoded
        .to_sentence_into("LC", &mut out)
        .expect("encode into buffer");
    assert_eq!(out.strip_suffix("\r\n"), Some(FIXTURE));
    let frame = parse_frame(&out).expect("encoded frame checksum");
    assert_eq!(NmeaSentence::parse(&frame), decoded);
}

#[test]
fn dispatch() {
    let expected = NmeaSentence::Lcd(expected());
    let frame = parse_frame(FIXTURE).expect("fixture checksum");
    let mut fields = Vec::with_capacity(frame.fields.len());
    let borrowed = parse_frame_into(FIXTURE, &mut fields).expect("borrowed frame");
    assert_eq!(NmeaSentence::parse(&frame), expected);
    assert_eq!(NmeaSentence::parse_ref(borrowed), expected);
}

#[test]
fn roundtrip() {
    let original = NmeaSentence::Lcd(expected());
    let encoded = original.to_sentence("LC").expect("encode frame");
    let frame = parse_frame(&encoded).expect("encoded frame checksum");
    assert_eq!(NmeaSentence::parse(&frame), original);
}
