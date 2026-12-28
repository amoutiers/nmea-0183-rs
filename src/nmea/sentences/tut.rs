use crate::nmea::field::{FieldReader, FieldWriter, NmeaEncodable};

/// TUT - Transmission of Multi-language Text.
///
/// Wire: `source,total,sentence,sequence,translation_code,text_body`
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Tut {
    /// Talker ID of the equipment that originated the text.
    pub source_identifier: Option<String>,
    /// Total number of sentences, preserved as hexadecimal text.
    pub total_sentences: Option<String>,
    /// Current sentence number, preserved as hexadecimal text.
    pub sentence_number: Option<String>,
    /// Identifies the group of sentence fragments (0-9).
    pub sequential_message_identifier: Option<u8>,
    /// Character coding system for `text_body` (for example `U`, `A`, or `PXYZ`).
    pub translation_code: Option<String>,
    /// Encoded text, preserved in its wire hexadecimal form.
    pub text_body: Option<String>,
}

impl Tut {
    /// Parse fields from a decoded NMEA frame.
    /// Missing or malformed fields become `None`.
    pub fn parse(fields: &[&str]) -> Self {
        let mut r = FieldReader::new(fields);
        Self {
            source_identifier: r.string(),
            total_sentences: r.string(),
            sentence_number: r.string(),
            sequential_message_identifier: r.u8(),
            translation_code: r.string(),
            text_body: r.string(),
        }
    }
}

impl Tut {
    fn write_fields(&self, w: &mut FieldWriter<'_>) {
        w.string(self.source_identifier.as_deref());
        w.string(self.total_sentences.as_deref());
        w.string(self.sentence_number.as_deref());
        w.u8(self.sequential_message_identifier);
        w.string(self.translation_code.as_deref());
        w.string(self.text_body.as_deref());
    }
}

impl NmeaEncodable for Tut {
    const SENTENCE_TYPE: &str = "TUT";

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
    fn tut_empty() {
        assert_eq!(Tut::parse(&[]), Tut::default());
        assert_eq!(Tut::parse(&[""; 6]), Tut::default());
        assert_eq!(Tut::default().encode().expect("empty fields"), [""; 6]);
    }

    #[test]
    fn tut_encode_roundtrip() {
        let original = Tut {
            source_identifier: Some("SD".into()),
            sentence_number: Some("0B".into()),
            sequential_message_identifier: Some(5),
            ..Default::default()
        };
        let encoded = original.to_sentence("IN").expect("encode");
        let frame = parse_frame(&encoded).expect("encoded frame checksum");
        assert_eq!(Tut::parse(&frame.fields), original);
    }

    #[test]
    fn tut_fields_nmea_301() {
        let frame = parse_frame("$INTUT,SD,01,01,1,A,5368616C6C6F7720576174657221*4B")
            .expect("fixture checksum");
        let decoded = Tut::parse(&frame.fields);
        assert_eq!(decoded.sequential_message_identifier, Some(1));
        assert_eq!(decoded.encode().expect("encode fields"), frame.fields);
    }
}
