//! AIS position report — Types 1, 2, 3 (Class A).

use super::common::PositionTimestamp;
use crate::ais::armor::BitSource;

use super::common::{AisClass, NavigationStatus};
use super::utils::{
    decode_cog, decode_heading, decode_latitude, decode_longitude, decode_rot, decode_sog,
};

/// AIS Position Report — Types 1, 2, 3 (Class A) and 18 (Class B) and 19 (B+).
#[derive(Debug, Clone, PartialEq)]
pub struct PositionReport {
    pub msg_type: u8,
    /// Protocol repeat indicator (0-3).
    pub repeat_indicator: u8,
    pub mmsi: u32,
    pub nav_status: Option<NavigationStatus>,
    /// Rate of turn — raw ITU ROT_AIS indicator (not deg/min). None if not available.
    pub rate_of_turn: Option<f32>,
    pub sog: Option<f32>,
    pub position_accuracy: bool,
    pub longitude: Option<f64>,
    pub latitude: Option<f64>,
    pub cog: Option<f32>,
    /// True heading in degrees (integer, 0-359). AIS has no fractional resolution for heading.
    pub heading: Option<u16>,
    pub timestamp: PositionTimestamp,
    /// Manoeuvre indicator, present only in Types 1/2/3.
    pub maneuver_indicator: Option<u8>,
    /// Receiver autonomous integrity monitoring flag.
    pub raim: bool,
    /// Raw 19-bit radio communication state, present in Types 1/2/3 and 18.
    /// `None` when a Type 1/2/3 message is too short to hold it.
    pub communication_state: Option<u32>,
    /// Type 18 Class B capability metadata.
    pub class_b: Option<ClassBPositionMetadata>,
    /// Type 19 Class B extended static data.
    pub class_b_extended: Option<ClassBExtendedData>,
    pub ais_class: AisClass,
}

/// Type 18 Class B capability and communication-state selector fields.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClassBPositionMetadata {
    pub transmit_power_low: bool,
    pub class_b_cs: bool,
    pub display_available: bool,
    pub dsc_capable: bool,
    pub full_band_capable: bool,
    pub message_22_capable: bool,
    pub assigned_mode: bool,
    pub communication_state_selector: bool,
}

/// Static extension carried by a Type 19 Class B position report.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClassBExtendedData {
    pub vessel_name: String,
    pub ship_type: u8,
    pub dimension_to_bow: u16,
    pub dimension_to_stern: u16,
    pub dimension_to_port: u8,
    pub dimension_to_starboard: u8,
    pub position_fixing_device: u8,
    pub dte: bool,
    pub assigned_mode: bool,
}

impl PositionReport {
    /// Decode a Type 1/2/3 Class A position report from AIS bits.
    ///
    /// The standard length is 168 bits; trailing bits are ignored. Some transmitters
    /// send 163 bits: the message is accepted without its communication state.
    /// Consumed elements must be canonical bits (0 or 1), MSB first.
    pub fn decode_class_a(bits: &[u8]) -> Option<Self> {
        Self::decode_class_a_bits(bits)
    }

    pub(crate) fn decode_class_a_bits<B: BitSource + ?Sized>(bits: &B) -> Option<Self> {
        if bits.bit_len() < 163 {
            return None;
        }

        let msg_type = bits.u32(0, 6)? as u8;
        let repeat_indicator = bits.u32(6, 2)? as u8;
        let mmsi = bits.u32(8, 30)?;
        let nav_status_raw = bits.u32(38, 4)? as u8;
        let rot_raw = bits.i32(42, 8)?;
        let sog_raw = bits.u32(50, 10)?;
        let accuracy = bits.u32(60, 1)? == 1;
        let lon_raw = bits.i32(61, 28)?;
        let lat_raw = bits.i32(89, 27)?;
        let cog_raw = bits.u32(116, 12)?;
        let hdg_raw = bits.u32(128, 9)?;
        let ts_raw = bits.u32(137, 6)? as u8;
        let maneuver_indicator = bits.u32(143, 2)? as u8;
        let raim = bits.u32(148, 1)? == 1;
        let communication_state = bits.u32(149, 19);

        Some(Self {
            msg_type,
            repeat_indicator,
            mmsi,
            nav_status: Some(NavigationStatus::from(nav_status_raw)),
            rate_of_turn: decode_rot(rot_raw),
            sog: decode_sog(sog_raw),
            position_accuracy: accuracy,
            longitude: decode_longitude(lon_raw),
            latitude: decode_latitude(lat_raw),
            cog: decode_cog(cog_raw),
            heading: decode_heading(hdg_raw),
            timestamp: PositionTimestamp::from_six_bits(ts_raw),
            maneuver_indicator: Some(maneuver_indicator),
            raim,
            communication_state,
            class_b: None,
            class_b_extended: None,
            ais_class: AisClass::A,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ais::messages::test_helpers::set_bits;

    #[test]
    fn type1_sentinels_decode_to_none() {
        // Build a 168-bit Type-1 buffer with every "not available" sentinel raw.
        let mut bits = vec![0u8; 168];
        set_bits(&mut bits, 0, 6, 1); // msg_type 1
        set_bits(&mut bits, 42, 8, 0x80); // ROT raw -128 (two's complement in 8 bits)
        set_bits(&mut bits, 50, 10, 1023); // SOG not available
        set_bits(&mut bits, 61, 28, 108_600_000); // lon 181deg (181 * 600000) - not available
        set_bits(&mut bits, 89, 27, 54_600_000); // lat 91deg (91 * 600000) - not available
        set_bits(&mut bits, 116, 12, 3600); // COG not available
        set_bits(&mut bits, 128, 9, 511); // heading not available

        let pos = PositionReport::decode_class_a(&bits).expect("decodes");
        assert_eq!(pos.rate_of_turn, None);
        assert_eq!(pos.sog, None);
        assert_eq!(pos.longitude, None);
        assert_eq!(pos.latitude, None);
        assert_eq!(pos.cog, None);
        assert_eq!(pos.heading, None);
    }

    #[test]
    fn type1_retains_protocol_metadata() {
        let mut bits = vec![0u8; 168];
        set_bits(&mut bits, 0, 6, 1);
        set_bits(&mut bits, 6, 2, 3);
        set_bits(&mut bits, 143, 2, 2);
        set_bits(&mut bits, 148, 1, 1);
        set_bits(&mut bits, 149, 19, 0x5_4321);

        let pos = PositionReport::decode_class_a(&bits).expect("decodes");
        assert_eq!(pos.repeat_indicator, 3);
        assert_eq!(pos.maneuver_indicator, Some(2));
        assert!(pos.raim);
        assert_eq!(pos.communication_state, Some(0x5_4321));
        assert_eq!(pos.class_b, None);
    }
}
