//! AIS static data report — Type 24 (Class B).

use crate::ais::armor::BitSource;

/// AIS Static Data Report — Type 24 (Class B).
///
/// Type 24 comes in two parts:
/// - Part A: vessel name
/// - Part B: callsign + ship type
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq)]
pub enum StaticDataReport {
    PartA {
        repeat_indicator: u8,
        mmsi: u32,
        vessel_name: String,
    },
    /// Auxiliary craft (MMSI `98XXXYYYY`) may send the MMSI of their mother ship in place
    /// of the dimensions. It is then in `mothership_mmsi` and the four dimensions are 0.
    PartB {
        repeat_indicator: u8,
        mmsi: u32,
        manufacturer_id: String,
        model_code: u8,
        serial_number: u32,
        callsign: String,
        ship_type: u8,
        dimension_to_bow: u16,
        dimension_to_stern: u16,
        dimension_to_port: u8,
        dimension_to_starboard: u8,
        mothership_mmsi: Option<u32>,
        position_fixing_device: u8,
        vdes_capabilities: u8,
    },
}

/// Whether the 30 dimension bits of an auxiliary craft hold the MMSI of its mother ship.
///
/// Some auxiliary craft send their real dimensions. The two cannot be confused: read as
/// dimensions, a ship MMSI (first digit 2 to 7) is a distance to the bow of 95 m or more.
pub(crate) fn is_mothership(mmsi: u32, dimensions: u32) -> bool {
    (980_000_000..=989_999_999).contains(&mmsi) && (200_000_000..=799_999_999).contains(&dimensions)
}

impl StaticDataReport {
    /// Decode a Type 24 static data report.
    ///
    /// Part B requires at least 168 bits and ignores trailing bits; part A requires at least 160 bits.
    /// Consumed elements must be canonical bits (0 or 1), MSB first.
    pub fn decode(bits: &[u8]) -> Option<Self> {
        Self::decode_bits(bits)
    }

    pub(crate) fn decode_bits<B: BitSource + ?Sized>(bits: &B) -> Option<Self> {
        if bits.bit_len() < 160 {
            return None;
        }

        let repeat_indicator = bits.u32(6, 2)? as u8;
        let mmsi = bits.u32(8, 30)?;
        let part_number = bits.u32(38, 2)?;

        match part_number {
            0 => {
                // Part A: vessel name
                let vessel_name = bits.string(40, 20)?;
                Some(Self::PartA {
                    repeat_indicator,
                    mmsi,
                    vessel_name,
                })
            }
            1 => {
                // Part B: callsign + ship type
                if bits.bit_len() < 168 {
                    return None;
                }
                let ship_type = bits.u32(40, 8)? as u8;
                let manufacturer_id = bits.string(48, 3)?;
                let model_code = bits.u32(66, 4)? as u8;
                let serial_number = bits.u32(70, 20)?;
                let callsign = bits.string(90, 7)?;
                let dimensions = bits.u32(132, 30)?;
                let mothership_mmsi = is_mothership(mmsi, dimensions).then_some(dimensions);
                let dimensions = if mothership_mmsi.is_some() {
                    0
                } else {
                    dimensions
                };
                let dimension_to_bow = (dimensions >> 21) as u16;
                let dimension_to_stern = ((dimensions >> 12) & 0x1ff) as u16;
                let dimension_to_port = ((dimensions >> 6) & 0x3f) as u8;
                let dimension_to_starboard = (dimensions & 0x3f) as u8;
                let position_fixing_device = bits.u32(162, 4)? as u8;
                let vdes_capabilities = bits.u32(166, 2)? as u8;
                Some(Self::PartB {
                    repeat_indicator,
                    mmsi,
                    manufacturer_id,
                    model_code,
                    serial_number,
                    callsign,
                    ship_type,
                    dimension_to_bow,
                    dimension_to_stern,
                    dimension_to_port,
                    dimension_to_starboard,
                    mothership_mmsi,
                    position_fixing_device,
                    vdes_capabilities,
                })
            }
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ais::messages::test_helpers::set_bits;

    #[test]
    fn type24_retains_static_part_metadata() {
        let mut bits = vec![0u8; 168];
        set_bits(&mut bits, 0, 6, 24);
        set_bits(&mut bits, 6, 2, 3);
        set_bits(&mut bits, 38, 2, 1);
        set_bits(&mut bits, 40, 8, 70);
        set_bits(&mut bits, 48, 6, 19);
        set_bits(&mut bits, 54, 6, 9);
        set_bits(&mut bits, 60, 6, 13);
        set_bits(&mut bits, 66, 4, 7);
        set_bits(&mut bits, 70, 20, 42);
        set_bits(&mut bits, 132, 9, 8);
        set_bits(&mut bits, 141, 9, 4);
        set_bits(&mut bits, 150, 6, 2);
        set_bits(&mut bits, 156, 6, 3);
        set_bits(&mut bits, 162, 4, 1);
        set_bits(&mut bits, 166, 2, 2);

        assert_eq!(
            StaticDataReport::decode(&bits),
            Some(StaticDataReport::PartB {
                repeat_indicator: 3,
                mmsi: 0,
                manufacturer_id: "SIM".to_string(),
                model_code: 7,
                serial_number: 42,
                callsign: String::new(),
                ship_type: 70,
                dimension_to_bow: 8,
                dimension_to_stern: 4,
                dimension_to_port: 2,
                dimension_to_starboard: 3,
                mothership_mmsi: None,
                position_fixing_device: 1,
                vdes_capabilities: 2,
            })
        );
    }
}
