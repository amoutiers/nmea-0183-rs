use nmea_0183_rs::nmea::sentences::Dcn;
use nmea_0183_rs::{NmeaEncodable, parse_frame};

// Synthetic fixture based on IEC 61162-1:2007 p. 37.
const FIXTURE: &str = "$DEDCN,04,1A,12.5,A,2B,13.25,V,3C,14.75,A,V,A,V,0.5,N,2*66";

fn expected() -> Dcn {
    Dcn {
        chain_id: Some(4),
        red_zone: Some("1A".into()),
        red_line: Some(12.5),
        red_status: Some('A'),
        green_zone: Some("2B".into()),
        green_line: Some(13.25),
        green_status: Some('V'),
        purple_zone: Some("3C".into()),
        purple_line: Some(14.75),
        purple_status: Some('A'),
        red_navigation_use: Some('V'),
        green_navigation_use: Some('A'),
        purple_navigation_use: Some('V'),
        position_uncertainty_nm: Some(0.5),
        fix_basis: Some(2),
    }
}

#[test]
fn dcn_empty() {
    assert_eq!(Dcn::parse(&[]), Dcn::default());
    let encoded = Dcn::default()
        .to_sentence("DE")
        .expect("encode empty fields");
    let frame = parse_frame(&encoded).expect("parse empty frame");
    assert_eq!(Dcn::parse(&frame.fields), Dcn::default());
}

#[test]
fn dcn_encode_roundtrip() {
    let original = expected();
    let encoded = original.to_sentence("DE").expect("encode");
    assert_eq!(encoded.trim_end(), FIXTURE);
    let frame = parse_frame(&encoded).expect("parse encoded frame");
    assert_eq!(Dcn::parse(&frame.fields), original);
}

#[test]
fn dcn_values_synthetic() {
    let frame = parse_frame(FIXTURE).expect("fixture checksum");
    assert_eq!(frame.sentence_type, "DCN");
    assert_eq!(Dcn::parse(&frame.fields), expected());
}
