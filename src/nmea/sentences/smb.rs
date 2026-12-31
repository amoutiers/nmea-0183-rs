use crate::nmea::field::{FieldReader, FieldWriter, NmeaEncodable};

/// SMB - SafetyNET message body.
///
/// Wire layout: IEC 61162-1:2024 §8.3.96.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Smb {
    /// Total number of fragments (001 to 999).
    pub total_sentences: Option<u16>,
    /// Position of this fragment (001 to 999), optionally absent for a single fragment.
    pub sentence_number: Option<u16>,
    /// Identifier for matching fragments, optionally absent for a single fragment.
    pub sequence_id: Option<u8>,
    /// Message number linking this fragment to the associated SafetyNET header.
    pub message_number: Option<u32>,
    /// Message fragment with any caret escapes preserved.
    pub body: Option<String>,
}

impl Smb {
    /// Parse fields from a decoded NMEA frame.
    pub fn parse(fields: &[&str]) -> Self {
        let mut r = FieldReader::new(fields);
        Self {
            total_sentences: r.u16(),
            sentence_number: r.u16(),
            sequence_id: r.u8(),
            message_number: r.u32(),
            body: r.string(),
        }
    }

    fn write_fields(&self, w: &mut FieldWriter<'_>) {
        w.u16_padded(self.total_sentences, 3);
        w.u16_padded(self.sentence_number, 3);
        w.u8(self.sequence_id);
        w.u32(self.message_number);
        w.string(self.body.as_deref());
    }
}

impl NmeaEncodable for Smb {
    const SENTENCE_TYPE: &str = "SMB";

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
    fn smb_empty() {
        assert_eq!(Smb::parse(&[]), Smb::default());
        assert_eq!(Smb::parse(&[""; 5]), Smb::default());
        assert_eq!(Smb::default().encode().expect("empty fields"), [""; 5]);
    }

    #[test]
    fn smb_encode_roundtrip() {
        let original = Smb {
            total_sentences: Some(999),
            sentence_number: Some(256),
            body: Some("LINE^0D^0A".into()),
            ..Default::default()
        };
        let encoded = original.to_sentence("CS").expect("encode");
        let frame = parse_frame(&encoded).expect("encoded frame checksum");
        assert_eq!(Smb::parse(&frame.fields), original);
    }

    #[test]
    fn smb_fields_iec() {
        let frame = parse_frame("$CSSMB,008,008,0,123456,^0A     DUTY OFFICER*36").expect("fixture checksum");
        let decoded = Smb::parse(&frame.fields);
        assert_eq!(decoded.encode().expect("encode fields"), frame.fields);
    }
}
