use nmea_0183_rs::nmea::sentences::{Oln, OlnPair};
use nmea_0183_rs::{NmeaEncodable, parse_frame};

// Synthetic fixture based on NMEA 0183 Sentences Not Recommended for New Designs (2008), p. 8.
const FIXTURE: &str = "$OMOLN,AB,012,034,AC,123,045,GH,234,056*6E";

fn expected() -> Oln {
    Oln {
        pairs: [
            OlnPair {
                stations: Some("AB".into()),
                lane: Some(12),
                centilane: Some(34),
            },
            OlnPair {
                stations: Some("AC".into()),
                lane: Some(123),
                centilane: Some(45),
            },
            OlnPair {
                stations: Some("GH".into()),
                lane: Some(234),
                centilane: Some(56),
            },
        ],
    }
}

#[test]
fn oln_empty() {
    assert_eq!(Oln::parse(&[]), Oln::default());
    let encoded = Oln::default()
        .to_sentence("OM")
        .expect("encode empty fields");
    let frame = parse_frame(&encoded).expect("parse empty frame");
    assert_eq!(Oln::parse(&frame.fields), Oln::default());
}

#[test]
fn oln_encode_roundtrip() {
    let original = expected();
    let encoded = original.to_sentence("OM").expect("encode");
    assert_eq!(encoded.trim_end(), FIXTURE);
    let frame = parse_frame(&encoded).expect("parse encoded frame");
    assert_eq!(Oln::parse(&frame.fields), original);
}

#[test]
fn oln_values_synthetic() {
    let frame = parse_frame(FIXTURE).expect("fixture checksum");
    assert_eq!(frame.sentence_type, "OLN");
    assert_eq!(Oln::parse(&frame.fields), expected());
}

#[test]
fn oln_missing_pair_synthetic() {
    // Synthetic fixture based on NMEA 0183 Sentences Not Recommended for New Designs (2008), p. 8.
    let fixture = "$OMOLN,AB,012,034,,,,GH,234,056*6D";
    let frame = parse_frame(fixture).expect("fixture checksum");
    let expected = Oln {
        pairs: [
            OlnPair {
                stations: Some("AB".into()),
                lane: Some(12),
                centilane: Some(34),
            },
            OlnPair {
                stations: None,
                lane: None,
                centilane: None,
            },
            OlnPair {
                stations: Some("GH".into()),
                lane: Some(234),
                centilane: Some(56),
            },
        ],
    };
    assert_eq!(Oln::parse(&frame.fields), expected);
    let encoded = expected.to_sentence("OM").expect("encode");
    assert_eq!(encoded.trim_end(), fixture);
}
