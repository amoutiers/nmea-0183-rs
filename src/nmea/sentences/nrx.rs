use crate::nmea::field::{FieldReader, FieldWriter, NmeaEncodable};

/// NRX - Maritime Safety Information received message.
///
/// Wire layout: IEC 61162-1:2024 §8.3.73.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Nrx {
    /// Total number of fragments (001 to 999).
    pub total_sentences: Option<u16>,
    /// Position of this fragment (001 to 999).
    pub sentence_number: Option<u16>,
    /// Identifier for matching fragments (00 to 99).
    pub sequence_id: Option<u8>,
    /// Four-character NAVTEX message code, absent for other MSI sources.
    pub message_code: Option<String>,
    /// Reception frequency table index.
    pub frequency_table: Option<char>,
    /// UTC reception time in NMEA wire format.
    pub time: Option<String>,
    /// UTC reception day.
    pub day: Option<u8>,
    /// UTC reception month.
    pub month: Option<u8>,
    /// UTC reception year.
    pub year: Option<u16>,
    /// Total number of message characters before wire escaping.
    pub total_characters: Option<u32>,
    /// Number of bad characters in the message.
    pub bad_characters: Option<u32>,
    /// Reception status.
    pub status: Option<char>,
    /// Message fragment with any caret escapes preserved.
    pub body: Option<String>,
}

impl Nrx {
    /// Parse fields from a decoded NMEA frame.
    pub fn parse(fields: &[&str]) -> Self {
        let mut r = FieldReader::new(fields);
        Self {
            total_sentences: r.u16(),
            sentence_number: r.u16(),
            sequence_id: r.u8(),
            message_code: r.string(),
            frequency_table: r.char(),
            time: r.string(),
            day: r.u8(),
            month: r.u8(),
            year: r.u16(),
            total_characters: r.u32(),
            bad_characters: r.u32(),
            status: r.char(),
            body: r.string(),
        }
    }

    fn write_fields(&self, w: &mut FieldWriter<'_>) {
        w.u16_padded(self.total_sentences, 3);
        w.u16_padded(self.sentence_number, 3);
        w.u16_padded(self.sequence_id.map(u16::from), 2);
        w.string(self.message_code.as_deref());
        w.char(self.frequency_table);
        w.string(self.time.as_deref());
        w.u16_padded(self.day.map(u16::from), 2);
        w.u16_padded(self.month.map(u16::from), 2);
        w.u16_padded(self.year, 4);
        w.u32(self.total_characters);
        w.u32(self.bad_characters);
        w.char(self.status);
        w.string(self.body.as_deref());
    }
}

impl NmeaEncodable for Nrx {
    const SENTENCE_TYPE: &str = "NRX";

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
    fn nrx_empty() {
        assert_eq!(Nrx::parse(&[]), Nrx::default());
        assert_eq!(Nrx::parse(&[""; 13]), Nrx::default());
        assert_eq!(Nrx::default().encode().expect("empty fields"), [""; 13]);
    }

    #[test]
    fn nrx_encode_roundtrip() {
        let original = Nrx {
            total_sentences: Some(999),
            sentence_number: Some(256),
            body: Some("LINE^0D^0A".into()),
            ..Default::default()
        };
        let encoded = original.to_sentence("CR").expect("encode");
        let frame = parse_frame(&encoded).expect("encoded frame checksum");
        assert_eq!(Nrx::parse(&frame.fields), original);
    }

    #[test]
    fn nrx_fields_pynmeagps() {
        let frame = parse_frame(
            "$CRNRX,007,001,00,IE69,1,135600,27,06,2001,241,3,A,============================*09",
        )
        .expect("fixture checksum");
        let decoded = Nrx::parse(&frame.fields);
        assert_eq!(decoded.encode().expect("encode fields"), frame.fields);
    }
}
