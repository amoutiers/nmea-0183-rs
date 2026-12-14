//! AIS position report — Type 19 (Class B+ extended).

use super::common::PositionTimestamp;
use crate::ais::armor::BitSource;

use super::common::AisClass;
use super::position_a::{ClassBExtendedData, PositionReport};
use super::utils::{decode_cog, decode_heading, decode_latitude, decode_longitude, decode_sog};

impl PositionReport {
    /// Decode a Type 19 Class B+ extended position report.
    pub fn decode_class_b_extended(bits: &[u8]) -> Option<Self> {
        Self::decode_class_b_extended_bits(bits)
    }

    pub(crate) fn decode_class_b_extended_bits<B: BitSource + ?Sized>(bits: &B) -> Option<Self> {
        if bits.bit_len() < 312 {
            return None;
        }

        let msg_type = bits.u32(0, 6)? as u8;
        let repeat_indicator = bits.u32(6, 2)? as u8;
        let mmsi = bits.u32(8, 30)?;
        let sog_raw = bits.u32(46, 10)?;
        let accuracy = bits.u32(56, 1)? == 1;
        let lon_raw = bits.i32(57, 28)?;
        let lat_raw = bits.i32(85, 27)?;
        let cog_raw = bits.u32(112, 12)?;
        let hdg_raw = bits.u32(124, 9)?;
        let ts_raw = bits.u32(133, 6)? as u8;
        let raim = bits.u32(305, 1)? == 1;
        let class_b_extended = ClassBExtendedData {
            vessel_name: bits.string(143, 20)?,
            ship_type: bits.u32(263, 8)? as u8,
            dimension_to_bow: bits.u32(271, 9)? as u16,
            dimension_to_stern: bits.u32(280, 9)? as u16,
            dimension_to_port: bits.u32(289, 6)? as u8,
            dimension_to_starboard: bits.u32(295, 6)? as u8,
            position_fixing_device: bits.u32(301, 4)? as u8,
            dte: bits.u32(306, 1)? == 1,
            assigned_mode: bits.u32(307, 1)? == 1,
        };

        Some(Self {
            msg_type,
            repeat_indicator,
            mmsi,
            nav_status: None,
            rate_of_turn: None,
            sog: decode_sog(sog_raw),
            position_accuracy: accuracy,
            longitude: decode_longitude(lon_raw),
            latitude: decode_latitude(lat_raw),
            cog: decode_cog(cog_raw),
            heading: decode_heading(hdg_raw),
            timestamp: PositionTimestamp::from_six_bits(ts_raw),
            maneuver_indicator: None,
            raim,
            communication_state: None,
            class_b: None,
            class_b_extended: Some(class_b_extended),
            ais_class: AisClass::BPlus,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ais::messages::test_helpers::set_bits;

    #[test]
    fn type19_retains_static_extensions() {
        let mut bits = vec![0u8; 312];
        set_bits(&mut bits, 0, 6, 19);
        set_bits(&mut bits, 6, 2, 1);
        set_bits(&mut bits, 143, 6, 20); // T
        set_bits(&mut bits, 149, 6, 5); // E
        set_bits(&mut bits, 155, 6, 19); // S
        set_bits(&mut bits, 161, 6, 20); // T
        set_bits(&mut bits, 263, 8, 70);
        set_bits(&mut bits, 271, 9, 10);
        set_bits(&mut bits, 280, 9, 5);
        set_bits(&mut bits, 289, 6, 2);
        set_bits(&mut bits, 295, 6, 3);
        set_bits(&mut bits, 301, 4, 1);
        set_bits(&mut bits, 305, 1, 1);
        set_bits(&mut bits, 306, 1, 1);
        set_bits(&mut bits, 307, 1, 1);

        let pos = PositionReport::decode_class_b_extended(&bits).expect("decodes");
        assert_eq!(pos.repeat_indicator, 1);
        assert!(pos.raim);
        assert_eq!(
            pos.class_b_extended,
            Some(ClassBExtendedData {
                vessel_name: "TEST".to_string(),
                ship_type: 70,
                dimension_to_bow: 10,
                dimension_to_stern: 5,
                dimension_to_port: 2,
                dimension_to_starboard: 3,
                position_fixing_device: 1,
                dte: true,
                assigned_mode: true,
            })
        );
    }
}
