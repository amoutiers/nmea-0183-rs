//! AIS Type 8 — Binary Broadcast Message.

use crate::ais::armor::BitSource;

/// AIS Type 8 — Binary Broadcast Message.
///
/// Broadcasts application-specific data identified by DAC and FID.
/// The `data` field contains raw bits (one byte per bit).
#[derive(Debug, Clone, PartialEq)]
pub struct BinaryBroadcast {
    pub repeat_indicator: u8,
    pub mmsi: u32,
    /// Designated Area Code.
    pub dac: u16,
    /// Functional ID.
    pub fid: u8,
    /// Application-specific binary data (raw bits).
    pub data: Vec<u8>,
}

impl BinaryBroadcast {
    pub(crate) fn decode<B: BitSource + ?Sized>(bits: &B) -> Option<Self> {
        if bits.bit_len() < 56 {
            return None;
        }
        let repeat_indicator = bits.u32(6, 2)? as u8;
        let mmsi = bits.u32(8, 30)?;
        let dac = bits.u32(40, 10)? as u16;
        let fid = bits.u32(50, 6)? as u8;
        let data = if bits.bit_len() > 56 {
            bits.to_bit_vec(56, bits.bit_len())
        } else {
            Vec::new()
        };
        Some(Self {
            repeat_indicator,
            mmsi,
            dac,
            fid,
            data,
        })
    }
}
