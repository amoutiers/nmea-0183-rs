//! AIS Type 22 — Channel management.

use crate::ais::armor::BitSource;

/// Area or destination layout selected by a Type 22 message.
#[derive(Debug, Clone, PartialEq)]
pub enum ChannelManagementScope {
    Geographic {
        northeast_longitude: Option<f64>,
        northeast_latitude: Option<f64>,
        southwest_longitude: Option<f64>,
        southwest_latitude: Option<f64>,
    },
    Addressed {
        station_1_mmsi: u32,
        station_2_mmsi: u32,
    },
}

/// AIS Type 22 channel management message.
#[derive(Debug, Clone, PartialEq)]
pub struct ChannelManagement {
    pub repeat_indicator: u8,
    pub mmsi: u32,
    pub channel_a: u16,
    pub channel_b: u16,
    pub tx_rx_mode: u8,
    pub power_low: bool,
    pub scope: ChannelManagementScope,
    pub channel_a_bandwidth: bool,
    pub channel_b_bandwidth: bool,
    pub transitional_zone_size: u8,
}

impl ChannelManagement {
    pub(crate) fn decode<B: BitSource + ?Sized>(bits: &B) -> Option<Self> {
        if bits.bit_len() < 168 {
            return None;
        }
        let addressed = bits.u32(139, 1)? == 1;
        let scope = if addressed {
            let station_1_mmsi = (bits.u32(69, 18)? << 12) | (bits.u32(87, 17)? >> 5);
            let station_2_mmsi = (bits.u32(104, 18)? << 12) | (bits.u32(122, 17)? >> 5);
            ChannelManagementScope::Addressed {
                station_1_mmsi,
                station_2_mmsi,
            }
        } else {
            ChannelManagementScope::Geographic {
                northeast_longitude: decode_longitude(bits.i32(69, 18)?),
                northeast_latitude: decode_latitude(bits.i32(87, 17)?),
                southwest_longitude: decode_longitude(bits.i32(104, 18)?),
                southwest_latitude: decode_latitude(bits.i32(122, 17)?),
            }
        };
        Some(Self {
            repeat_indicator: bits.u32(6, 2)? as u8,
            mmsi: bits.u32(8, 30)?,
            channel_a: bits.u32(40, 12)? as u16,
            channel_b: bits.u32(52, 12)? as u16,
            tx_rx_mode: bits.u32(64, 4)? as u8,
            power_low: bits.u32(68, 1)? == 1,
            scope,
            channel_a_bandwidth: bits.u32(140, 1)? == 1,
            channel_b_bandwidth: bits.u32(141, 1)? == 1,
            transitional_zone_size: bits.u32(142, 3)? as u8,
        })
    }
}

fn decode_longitude(value: i32) -> Option<f64> {
    let value = f64::from(value) / 600.0;
    (-180.0..=180.0).contains(&value).then_some(value)
}

fn decode_latitude(value: i32) -> Option<f64> {
    let value = f64::from(value) / 600.0;
    (-90.0..=90.0).contains(&value).then_some(value)
}
