use crate::nmea::field::{FieldReader, FieldWriter, NmeaEncodable};

/// SM3 - SafetyNET circular area header.
///
/// Wire layout: IEC 61162-1:2024 §8.3.94.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Sm3 {
    /// Safety information completeness, A or V.
    pub status: Option<char>,
    /// EGC receiver's message number shared with SMB.
    pub message_number: Option<u32>,
    /// Sequence number of the originating land earth station.
    pub les_sequence: Option<u32>,
    /// Identifier of the originating land earth station.
    pub les_id: Option<u16>,
    /// Ocean region code.
    pub ocean_region: Option<u8>,
    /// Safety information priority code.
    pub priority: Option<u8>,
    /// SafetyNET service code.
    pub service: Option<u8>,
    /// Presentation code.
    pub presentation: Option<u8>,
    /// UTC reception year.
    pub year: Option<u16>,
    /// UTC reception month.
    pub month: Option<u8>,
    /// UTC reception day.
    pub day: Option<u8>,
    /// UTC reception hour.
    pub hour: Option<u8>,
    /// UTC reception minute.
    pub minute: Option<u8>,
    /// Centre latitude magnitude in whole degrees.
    pub latitude_deg: Option<u16>,
    /// Centre latitude hemisphere.
    pub north_south: Option<char>,
    /// Centre longitude magnitude in whole degrees.
    pub longitude_deg: Option<u16>,
    /// Centre longitude hemisphere.
    pub east_west: Option<char>,
    /// Radius in nautical miles.
    pub radius_nm: Option<u16>,
}

impl Sm3 {
    /// Parse decoded frame fields. Missing or malformed fields become None where applicable.
    pub fn parse(fields: &[&str]) -> Self {
        let mut r = FieldReader::new(fields);
        Self {
            status: r.char(),
            message_number: r.u32(),
            les_sequence: r.u32(),
            les_id: r.u16(),
            ocean_region: r.u8(),
            priority: r.u8(),
            service: r.u8(),
            presentation: r.u8(),
            year: r.u16(),
            month: r.u8(),
            day: r.u8(),
            hour: r.u8(),
            minute: r.u8(),
            latitude_deg: r
                .u16()
                .filter(|value| value % 100 == 0 && *value <= 9000)
                .map(|value| value / 100),
            north_south: r.char(),
            longitude_deg: r
                .u16()
                .filter(|value| value % 100 == 0 && *value <= 18000)
                .map(|value| value / 100),
            east_west: r.char(),
            radius_nm: r.u16(),
        }
    }
}

impl NmeaEncodable for Sm3 {
    const SENTENCE_TYPE: &str = "SM3";

    fn encode(&self) -> Result<Vec<String>, crate::EncodeError> {
        if self.latitude_deg.is_some_and(|degrees| degrees > 90)
            || self.longitude_deg.is_some_and(|degrees| degrees > 180)
        {
            return Err(crate::EncodeError::InvalidCoordinate);
        }
        let mut w = FieldWriter::new();
        w.char(self.status);
        w.u32(self.message_number);
        w.string(
            self.les_sequence
                .map(|value| format!("{value:06}"))
                .as_deref(),
        );
        w.string(self.les_id.map(|value| format!("{value:03}")).as_deref());
        w.u8(self.ocean_region);
        w.u8(self.priority);
        w.string(self.service.map(|value| format!("{value:02}")).as_deref());
        w.string(
            self.presentation
                .map(|value| format!("{value:02}"))
                .as_deref(),
        );
        w.string(self.year.map(|value| format!("{value:04}")).as_deref());
        w.string(self.month.map(|value| format!("{value:02}")).as_deref());
        w.string(self.day.map(|value| format!("{value:02}")).as_deref());
        w.string(self.hour.map(|value| format!("{value:02}")).as_deref());
        w.string(self.minute.map(|value| format!("{value:02}")).as_deref());
        w.string(
            self.latitude_deg
                .map(|value| format!("{value:02}00"))
                .as_deref(),
        );
        w.char(self.north_south);
        w.string(
            self.longitude_deg
                .map(|value| format!("{value:03}00"))
                .as_deref(),
        );
        w.char(self.east_west);
        w.string(self.radius_nm.map(|value| format!("{value:03}")).as_deref());
        w.finish()
    }
}
