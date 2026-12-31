use crate::nmea::field::{FieldReader, FieldWriter, NmeaEncodable};

/// NRM - NAVTEX receiver mask.
///
/// Wire layout: IEC 61162-1:2024 §8.3.72.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Nrm {
    /// Receiver mask operation code.
    pub function: Option<char>,
    /// Frequency table index.
    pub frequency_table: Option<char>,
    /// Transmitter coverage mask as hexadecimal text.
    pub transmit_coverage_mask: Option<String>,
    /// Message type mask as hexadecimal text.
    pub message_type_mask: Option<String>,
    /// Command or response status.
    pub status: Option<char>,
}

impl Nrm {
    /// Parse fields from a decoded NMEA frame.
    pub fn parse(fields: &[&str]) -> Self {
        let mut r = FieldReader::new(fields);
        Self {
            function: r.char(),
            frequency_table: r.char(),
            transmit_coverage_mask: r.string(),
            message_type_mask: r.string(),
            status: r.char(),
        }
    }

    fn write_fields(&self, w: &mut FieldWriter<'_>) {
        w.char(self.function);
        w.char(self.frequency_table);
        w.string(self.transmit_coverage_mask.as_deref());
        w.string(self.message_type_mask.as_deref());
        w.char(self.status);
    }
}

impl NmeaEncodable for Nrm {
    const SENTENCE_TYPE: &str = "NRM";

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
    fn nrm_empty() {
        assert_eq!(Nrm::parse(&[]), Nrm::default());
        assert_eq!(Nrm::parse(&[""; 5]), Nrm::default());
        assert_eq!(Nrm::default().encode().expect("empty fields"), [""; 5]);
    }

    #[test]
    fn nrm_encode_roundtrip() {
        let original = Nrm {
            frequency_table: Some('2'),
            ..Default::default()
        };
        let encoded = original.to_sentence("IN").expect("encode");
        let frame = parse_frame(&encoded).expect("encoded frame checksum");
        assert_eq!(Nrm::parse(&frame.fields), original);
    }

    #[test]
    fn nrm_fields_pynmeagps() {
        let frame = parse_frame("$INNRM,2,1,00001E1F,00000023,C*38").expect("fixture checksum");
        let decoded = Nrm::parse(&frame.fields);
        assert_eq!(decoded.encode().expect("encode fields"), frame.fields);
    }
}
