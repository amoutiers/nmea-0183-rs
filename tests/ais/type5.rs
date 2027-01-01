//! AIS Type 5 — Static and Voyage Related Data (multi-fragment).
#![cfg(feature = "ais")]

use super::expect_message;
use nmea_0183_rs::ais::{AisClass, AisDecodeOutcome, AisMessage, AisParser};
use nmea_0183_rs::parse_frame;

#[test]
fn type_5_multi_fragment_static_voyage_gpsd() {
    let mut parser = AisParser::new();

    let f1 = parse_frame(
        "!AIVDM,2,1,1,A,55?MbV02;H;s<HtKR20EHE:0@T4@Dn2222222216L961O5Gf0NSQEp6ClRp8,0*1C",
    )
    .expect("valid Type 5 fragment 1");
    assert!(
        matches!(parser.decode(&f1), Ok(AisDecodeOutcome::Pending)),
        "fragment 1 should be Pending"
    );

    let f2 = parse_frame("!AIVDM,2,2,1,A,88888888880,2*25").expect("valid Type 5 fragment 2");
    let msg = expect_message(
        parser
            .decode(&f2)
            .expect("fragment 2 should complete Type 5"),
    );

    match msg {
        AisMessage::StaticVoyage(svd) => {
            assert!(svd.mmsi > 0, "MMSI should be non-zero");
            assert!(
                !svd.vessel_name.is_empty(),
                "vessel_name should not be empty"
            );
            assert_eq!(svd.ais_class, AisClass::A, "Type 5 should be Class A");
        }
        other => panic!("expected StaticVoyage, got {other:?}"),
    }
}

#[test]
fn type5_values() {
    let mut parser = AisParser::new();
    let f1 = parse_frame(
        "!AIVDM,2,1,1,A,55?MbV02;H;s<HtKR20EHE:0@T4@Dn2222222216L961O5Gf0NSQEp6ClRp8,0*1C",
    )
    .expect("valid Type 5 fragment 1");
    assert!(
        matches!(parser.decode(&f1), Ok(AisDecodeOutcome::Pending)),
        "fragment 1 should be Pending"
    );
    let f2 = parse_frame("!AIVDM,2,2,1,A,88888888880,2*25").expect("valid Type 5 fragment 2");
    let msg = expect_message(
        parser
            .decode(&f2)
            .expect("fragment 2 should complete Type 5"),
    );
    match msg {
        AisMessage::StaticVoyage(sv) => {
            assert_eq!(sv.mmsi, 351759000);
            assert_eq!(sv.callsign, "3FOF8");
            assert_eq!(sv.vessel_name, "EVER DIADEM");
            assert_eq!(sv.ship_type, 70);
        }
        other => panic!("expected StaticVoyage, got {other:?}"),
    }
}

// Exact raw-bit boundaries, not a fictitious overlength single-fragment capture.
#[test]
fn type5_minimum_bit_length() {
    use nmea_0183_rs::ais::messages::StaticVoyageData;
    let mut bits = vec![0; 424];
    super::set_ais_bits(&mut bits, 0, 6, 5);
    assert_eq!(StaticVoyageData::decode(&bits[..419]), None);
    let message = StaticVoyageData::decode(&bits).expect("minimum Type 5");
    assert_eq!(message.mmsi, 0);
    assert_eq!(message.imo, 0);
    assert_eq!(message.callsign, "");
    assert_eq!(message.vessel_name, "");
    assert_eq!(message.eta_month, None);
    assert_eq!(message.draught_meters, None);
    assert!(!message.dte);
}

// gpsd documents transmitters that send 420 or 422 bits instead of 424:
// https://gitlab.com/gpsd/gpsd/-/blob/master/drivers/driver_ais.c
#[test]
fn type5_short_transmitters_synthetic() {
    use nmea_0183_rs::ais::messages::StaticVoyageData;
    let mut bits = vec![0; 424];
    super::set_ais_bits(&mut bits, 0, 6, 5);
    for index in 0..20 {
        super::set_ais_bits(&mut bits, 302 + index * 6, 6, 1);
    }
    for (length, characters) in [(420, 19), (422, 20)] {
        let message = StaticVoyageData::decode(&bits[..length]).expect("short Type 5");
        assert_eq!(message.destination, "A".repeat(characters));
        assert!(message.dte, "missing DTE bit means not available");
    }
}
