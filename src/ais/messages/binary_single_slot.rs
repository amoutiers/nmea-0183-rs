//! AIS Type 25 — Single slot binary message.

use crate::ais::armor::BitSource;

/// AIS Type 25 single-slot binary message.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BinarySingleSlot {
    pub repeat_indicator: u8,
    pub mmsi: u32,
    pub destination_mmsi: Option<u32>,
    /// `true` when an application identifier prefixes the binary data.
    pub binary_data_flag: bool,
    /// Raw binary payload, one bit per byte.
    pub data: Vec<u8>,
}

impl BinarySingleSlot {
    pub(crate) fn decode<B: BitSource + ?Sized>(bits: &B) -> Option<Self> {
        if bits.bit_len() < 40 {
            return None;
        }
        let addressed = bits.u32(38, 1)? == 1;
        let data_start = if addressed { 72 } else { 40 };
        if bits.bit_len() < data_start {
            return None;
        }
        Some(Self {
            repeat_indicator: bits.u32(6, 2)? as u8,
            mmsi: bits.u32(8, 30)?,
            destination_mmsi: if addressed {
                Some(bits.u32(40, 30)?)
            } else {
                None
            },
            binary_data_flag: bits.u32(39, 1)? == 1,
            data: bits.to_bit_vec(data_start, bits.bit_len()),
        })
    }
}
