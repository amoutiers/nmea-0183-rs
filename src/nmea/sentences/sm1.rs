use crate::nmea::field::{FieldReader, FieldWriter, NmeaEncodable};

/// SM1 - SafetyNET all-ships or NAVAREA/METAREA header.
///
/// Wire layout: IEC 61162-1:2024 §8.3.92.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Sm1 {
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
    /// Two-digit address code: NAVAREA/METAREA number, or `00` for all ships.
    pub address: Option<u8>,
}

impl Sm1 {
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
            address: r.u8(),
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
        w.u16_padded(self.address.map(u16::from), 2);
    }
}

impl NmeaEncodable for Sm1 {
    const SENTENCE_TYPE: &str = "SM1";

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
    fn sm1_empty() {
        assert_eq!(Sm1::parse(&[]), Sm1::default());
        assert_eq!(Sm1::parse(&[""; 14]), Sm1::default());
        assert_eq!(Sm1::default().encode().expect("empty fields"), [""; 14]);
    }

    #[test]
    fn sm1_encode_roundtrip() {
        let original = Sm1 {
            status: Some('V'),
            les_sequence: Some(42),
            year: Some(2026),
            address: Some(4),
            ..Default::default()
        };
        let encoded = original.to_sentence("CS").expect("encode");
        let frame = parse_frame(&encoded).expect("encoded frame checksum");
        assert_eq!(Sm1::parse(&frame.fields), original);
    }

    #[test]
    fn sm1_fields_synthetic() {
        let frame = parse_frame("$CSSM1,A,1234,010345,007,2,1,31,00,2024,03,02,07,05,04*4C").expect("fixture checksum");
        let decoded = Sm1::parse(&frame.fields);
        assert_eq!(decoded.encode().expect("encode fields"), frame.fields);
    }
}
