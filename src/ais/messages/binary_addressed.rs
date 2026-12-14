//! AIS Type 6 — Addressed Binary Message.

use crate::ais::armor::BitSource;

/// AIS Type 6 — Addressed Binary Message.
///
/// Carries application-specific data identified by DAC (Designated Area Code)
/// and FID (Functional ID). The `data` field contains raw bits (one byte per bit).
#[derive(Debug, Clone, PartialEq)]
pub struct BinaryAddressed {
    pub repeat_indicator: u8,
    pub mmsi: u32,
    /// Sequence number (0-3).
    pub sequence: u8,
    /// Destination MMSI.
    pub dest_mmsi: u32,
    /// Retransmit flag.
    pub retransmit: bool,
    /// Designated Area Code.
    pub dac: u16,
    /// Functional ID.
    pub fid: u8,
    /// Application-specific binary data (raw bits).
    pub data: Vec<u8>,
}

impl BinaryAddressed {
    pub(crate) fn decode<B: BitSource + ?Sized>(bits: &B) -> Option<Self> {
        if bits.bit_len() < 88 {
            return None;
        }
        let repeat_indicator = bits.u32(6, 2)? as u8;
        let mmsi = bits.u32(8, 30)?;
        let sequence = bits.u32(38, 2)? as u8;
        let dest_mmsi = bits.u32(40, 30)?;
        let retransmit = bits.u32(70, 1)? == 1;
        let dac = bits.u32(72, 10)? as u16;
        let fid = bits.u32(82, 6)? as u8;
        let data = if bits.bit_len() > 88 {
            bits.to_bit_vec(88, bits.bit_len())
        } else {
            Vec::new()
        };
        Some(Self {
            repeat_indicator,
            mmsi,
            sequence,
            dest_mmsi,
            retransmit,
            dac,
            fid,
            data,
        })
    }
}
