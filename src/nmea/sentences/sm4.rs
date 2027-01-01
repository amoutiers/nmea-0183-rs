use crate::nmea::field::{FieldReader, FieldWriter, NmeaEncodable};

/// SM4 - SafetyNET rectangular area header.
///
/// Wire layout: IEC 61162-1:2024 §8.3.95.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Sm4 {
    /// Safety information completeness, A or V.
    pub status: Option<char>,
    /// EGC receiver's message number shared with the SMB body.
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
    /// Southwest latitude magnitude in whole degrees. `None` when the received minutes are not zero.
    pub southwest_latitude_deg: Option<u16>,
    /// Southwest latitude hemisphere.
    pub north_south: Option<char>,
    /// Southwest longitude magnitude in whole degrees. `None` when the received minutes are not zero.
    pub southwest_longitude_deg: Option<u16>,
    /// Southwest longitude hemisphere.
    pub east_west: Option<char>,
    /// Northward extent of the rectangle in degrees.
    pub north_extent_deg: Option<u8>,
    /// Eastward extent of the rectangle in degrees.
    pub east_extent_deg: Option<u16>,
}

impl Sm4 {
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
            southwest_latitude_deg: r
                .u16()
                .filter(|value| value % 100 == 0 && *value <= 9000)
                .map(|value| value / 100),
            north_south: r.char(),
            southwest_longitude_deg: r
                .u16()
                .filter(|value| value % 100 == 0 && *value <= 18000)
                .map(|value| value / 100),
            east_west: r.char(),
            north_extent_deg: r.u8(),
            east_extent_deg: r.u16(),
        }
    }

    fn write_fields(&self, w: &mut FieldWriter<'_>) {
        w.char(self.status);
        w.u32(self.message_number);
        w.u32_padded(self.les_sequence, 6);
        w.u16_padded(self.les_id, 3);
        w.u8(self.ocean_region);
        w.u8(self.priority);
        w.u16_padded(self.service.map(u16::from), 2);
        w.u16_padded(self.presentation.map(u16::from), 2);
        w.u16_padded(self.year, 4);
        w.u16_padded(self.month.map(u16::from), 2);
        w.u16_padded(self.day.map(u16::from), 2);
        w.u16_padded(self.hour.map(u16::from), 2);
        w.u16_padded(self.minute.map(u16::from), 2);
        w.whole_degrees(self.southwest_latitude_deg, 2, 90);
        w.char(self.north_south);
        w.whole_degrees(self.southwest_longitude_deg, 3, 180);
        w.char(self.east_west);
        w.u16_padded(self.north_extent_deg.map(u16::from), 2);
        w.u16_padded(self.east_extent_deg, 3);
    }
}

impl NmeaEncodable for Sm4 {
    const SENTENCE_TYPE: &str = "SM4";

    fn encode(&self) -> Result<Vec<String>, crate::EncodeError> {
        let mut w = FieldWriter::new();
        self.write_fields(&mut w);
        w.finish()
    }

    fn to_sentence_into(&self, talker: &str, out: &mut String) -> Result<(), crate::EncodeError> {
        crate::nmea::field::encode_wire_into::<Self>(talker, out, |w| self.write_fields(w))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parse_frame;

    #[test]
    fn sm4_empty() {
        assert_eq!(Sm4::parse(&[]), Sm4::default());
        assert_eq!(Sm4::parse(&[""; 19]), Sm4::default());
        assert_eq!(Sm4::default().encode().expect("empty fields"), [""; 19]);
    }

    #[test]
    fn sm4_encode_roundtrip() {
        let original = Sm4 {
            status: Some('V'),
            les_sequence: Some(42),
            year: Some(2026),
            east_extent_deg: Some(25),
            ..Default::default()
        };
        let encoded = original.to_sentence("CS").expect("encode");
        let frame = parse_frame(&encoded).expect("encoded frame checksum");
        assert_eq!(Sm4::parse(&frame.fields), original);
    }

    #[test]
    fn sm4_fields_synthetic() {
        let frame = parse_frame("$CSSM4,A,1234,010345,007,2,1,04,00,2024,03,02,07,05,6000,N,01000,W,30,025*7D").expect("fixture checksum");
        let decoded = Sm4::parse(&frame.fields);
        assert_eq!(decoded.encode().expect("encode fields"), frame.fields);
    }
}
