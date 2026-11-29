use crate::nmea::field::{FieldReader, FieldWriter, NmeaEncodable};

/// SM2 - SafetyNET coastal warning area header.
///
/// Wire layout: IEC 61162-1:2024 §8.3.93.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Sm2 {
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
    /// NAVAREA/METAREA code.
    pub area_code: Option<u8>,
    /// Coastal warning area letter.
    pub coastal_area: Option<char>,
    /// Coastal warning subject letter.
    pub coastal_subject: Option<char>,
}

impl Sm2 {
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
            area_code: r.u8(),
            coastal_area: r.char(),
            coastal_subject: r.char(),
        }
    }
}

impl NmeaEncodable for Sm2 {
    const SENTENCE_TYPE: &str = "SM2";

    fn encode(&self) -> Result<Vec<String>, crate::EncodeError> {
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
        w.string(self.area_code.map(|value| format!("{value:02}")).as_deref());
        w.char(self.coastal_area);
        w.char(self.coastal_subject);
        w.finish()
    }
}
