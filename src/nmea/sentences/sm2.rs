use crate::nmea::field::{FieldReader, FieldWriter, NmeaEncodable};

/// SM2 - SafetyNET coastal warning area header.
///
/// Wire layout: IEC 61162-1:2024 §8.3.93.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Sm2 {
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
        w.u16_padded(self.area_code.map(u16::from), 2);
        w.char(self.coastal_area);
        w.char(self.coastal_subject);
    }
}

impl NmeaEncodable for Sm2 {
    const SENTENCE_TYPE: &str = "SM2";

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
    fn sm2_empty() {
        assert_eq!(Sm2::parse(&[]), Sm2::default());
        assert_eq!(Sm2::parse(&[""; 16]), Sm2::default());
        assert_eq!(Sm2::default().encode().expect("empty fields"), [""; 16]);
    }

    #[test]
    fn sm2_encode_roundtrip() {
        let original = Sm2 {
            status: Some('V'),
            les_sequence: Some(42),
            year: Some(2026),
            coastal_subject: Some('B'),
            ..Default::default()
        };
        let encoded = original.to_sentence("CS").expect("encode");
        let frame = parse_frame(&encoded).expect("encoded frame checksum");
        assert_eq!(Sm2::parse(&frame.fields), original);
    }

    #[test]
    fn sm2_fields_synthetic() {
        let frame = parse_frame("$CSSM2,A,1234,010345,007,2,1,13,00,2024,03,02,07,05,04,A,B*4C").expect("fixture checksum");
        let decoded = Sm2::parse(&frame.fields);
        assert_eq!(decoded.encode().expect("encode fields"), frame.fields);
    }
}
