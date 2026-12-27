use nmea_0183_rs::nmea::sentences::Gir;
use nmea_0183_rs::{NmeaEncodable, parse_frame};

// Synthetic layout test based on S.BIC, slide 4. Period and exponent are
// opaque test tokens, not a claim about their allowed values or units.
// https://upsa-space.com/wp-content/uploads/2025/11/std124-4-IECNMEA-251120N.pdf#page=4
const FIXTURE: &str = "$GNGIR,42,25.125,12.5,30.5,01,1.5,7,10.5*4A";

#[test]
fn gir_empty() {
    let frame = parse_frame("$GNGIR,,,,,,,,*55").expect("empty GIR");
    assert_eq!(Gir::parse(&frame.fields), Gir::default());
}

#[test]
fn gir_encode_roundtrip() {
    let original = Gir {
        sequence_number: Some(42),
        horizontal_alert_limit: Some(25.125),
        vertical_alert_limit: Some(12.5),
        alert_limit_3d: Some(30.5),
        integrity_risk_period: Some("01".into()),
        risk_scale_factor: Some(1.5),
        risk_exponent: Some("7".into()),
        time_to_alert: Some(10.5),
    };
    let wire = original.to_sentence("GN").expect("encode GIR");
    assert_eq!(wire.trim_end(), FIXTURE);
    let frame = parse_frame(&wire).expect("encoded GIR");
    assert_eq!(Gir::parse(&frame.fields), original);
}

#[test]
fn gir_sparse_synthetic() {
    let frame = parse_frame("$GNGIR,42,25.0,12.5,30.0,,1.5,,10.0*7A").expect("sparse GIR");
    let gir = Gir::parse(&frame.fields);
    assert_eq!(gir.integrity_risk_period, None);
    assert_eq!(gir.risk_exponent, None);
    assert_eq!(
        gir.encode().expect("fields").join(","),
        "42,25,12.5,30,,1.5,,10"
    );
    assert_eq!(
        Gir::parse(&["bad", "?", "?", "?", "", "?", "", "?"]),
        Gir::default()
    );
}

#[test]
fn gir_values_synthetic() {
    let frame = parse_frame(FIXTURE).expect("GIR checksum");
    let gir = Gir::parse(&frame.fields);
    assert_eq!(gir.sequence_number, Some(42));
    assert!((gir.horizontal_alert_limit.expect("horizontal") - 25.125).abs() < 0.0001);
    assert!((gir.vertical_alert_limit.expect("vertical") - 12.5).abs() < 0.001);
    assert!((gir.alert_limit_3d.expect("3D") - 30.5).abs() < 0.001);
    assert_eq!(gir.integrity_risk_period.as_deref(), Some("01"));
    assert!((gir.risk_scale_factor.expect("factor") - 1.5).abs() < 0.001);
    assert_eq!(gir.risk_exponent.as_deref(), Some("7"));
    assert!((gir.time_to_alert.expect("seconds") - 10.5).abs() < 0.001);
}
