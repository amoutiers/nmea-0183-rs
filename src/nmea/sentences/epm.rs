use crate::nmea::field::{FieldReader, FieldWriter, NmeaEncodable};

/// EPM - Command or report a long equipment property value.
///
/// Wire layout: IEC 61162-1:2024 §8.3.32.
/// Each value represents one sentence. Callers use the fragment numbers to
/// assemble the property and decode its wire escapes.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Epm {
    /// Message fragment count.
    pub total_sentences: Option<u32>,
    /// Index in the message.
    pub sentence_number: Option<u32>,
    /// Identifier shared by the fragments of a message.
    pub message_id: Option<u32>,
    /// Configuration command (C) or status report (R).
    pub status: Option<char>,
    /// Talker ID of the destination in a command, or of the reporting equipment.
    pub equipment_type: Option<String>,
    /// Equipment-specific identifier, such as a zero-padded MMSI.
    pub equipment_id: Option<String>,
    /// Property identifier defined by the equipment standard.
    pub property_id: Option<u32>,
    /// One part of the wire-escaped value in transmission order.
    pub value_fragment: Option<String>,
}

impl Epm {
    /// Parse decoded frame fields. Missing or malformed fields become None where applicable.
    pub fn parse(fields: &[&str]) -> Self {
        let mut r = FieldReader::new(fields);
        Self {
            total_sentences: r.u32(),
            sentence_number: r.u32(),
            message_id: r.u32(),
            status: r.char(),
            equipment_type: r.string(),
            equipment_id: r.string(),
            property_id: r.u32(),
            value_fragment: r.string(),
        }
    }
}

impl Epm {
    fn write_fields(&self, w: &mut FieldWriter<'_>) {
        w.string(
            self.total_sentences
                .map(|value| format!("{value:02}"))
                .as_deref(),
        );
        w.string(
            self.sentence_number
                .map(|value| format!("{value:02}"))
                .as_deref(),
        );
        w.string(
            self.message_id
                .map(|value| format!("{value:02}"))
                .as_deref(),
        );
        w.char(self.status);
        w.string(self.equipment_type.as_deref());
        w.string(self.equipment_id.as_deref());
        w.u32(self.property_id);
        w.string(self.value_fragment.as_deref());
    }
}

impl NmeaEncodable for Epm {
    const SENTENCE_TYPE: &str = "EPM";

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

    // Published example IEC 61162-1:2024 §8.3.32.
    const FIXTURE: &str =
        "$EIEPM,02,01,98,C,AI,503123450,1234,This-is-an-example-of-a-long-parameter*53";

    fn expected() -> Epm {
        Epm {
            total_sentences: Some(2),
            sentence_number: Some(1),
            message_id: Some(98),
            status: Some('C'),
            equipment_type: Some("AI".into()),
            equipment_id: Some("503123450".into()),
            property_id: Some(1234),
            value_fragment: Some("This-is-an-example-of-a-long-parameter".into()),
        }
    }

    #[test]
    fn epm_empty() {
        assert_eq!(Epm::parse(&[]), Epm::default());
        let encoded = Epm::default()
            .to_sentence("EI")
            .expect("encode empty fields");
        let frame = parse_frame(&encoded).expect("parse empty frame");
        assert_eq!(Epm::parse(&frame.fields), Epm::default());
    }

    #[test]
    fn epm_encode_roundtrip() {
        let original = expected();
        let encoded = original.to_sentence("EI").expect("encode");
        assert_eq!(encoded.trim_end(), FIXTURE);
        let frame = parse_frame(&encoded).expect("parse encoded frame");
        assert_eq!(Epm::parse(&frame.fields), original);
    }

    #[test]
    fn epm_escaped_fragment_synthetic() {
        // Synthetic fixture based on IEC 61162-1:2024 §8.3.32.
        let fixture = "$EIEPM,01,01,07,R,AI,,1234,a^2Cb^2Ac*6F";
        let frame = parse_frame(fixture).expect("fixture checksum");
        let expected = Epm {
            total_sentences: Some(1),
            sentence_number: Some(1),
            message_id: Some(7),
            status: Some('R'),
            equipment_type: Some("AI".into()),
            equipment_id: None,
            property_id: Some(1234),
            value_fragment: Some("a^2Cb^2Ac".into()),
        };
        assert_eq!(Epm::parse(&frame.fields), expected);
        let encoded = expected.to_sentence("EI").expect("encode");
        assert_eq!(encoded.trim_end(), fixture);
    }

    #[test]
    fn epm_second_fragment_iec() {
        // Example from IEC 61162-1:2024 §8.3.32.
        let fixture = "$EIEPM,02,02,98,C,AI,503123450,1234,-which-continues-over-multiple-messages*09";
        let frame = parse_frame(fixture).expect("fixture checksum");
        let expected = Epm {
            total_sentences: Some(2),
            sentence_number: Some(2),
            message_id: Some(98),
            status: Some('C'),
            equipment_type: Some("AI".into()),
            equipment_id: Some("503123450".into()),
            property_id: Some(1234),
            value_fragment: Some("-which-continues-over-multiple-messages".into()),
        };
        assert_eq!(Epm::parse(&frame.fields), expected);
        let encoded = expected.to_sentence("EI").expect("encode");
        assert_eq!(encoded.trim_end(), fixture);
    }

    #[test]
    fn epm_values_iec() {
        let frame = parse_frame(FIXTURE).expect("fixture checksum");
        assert_eq!(frame.sentence_type, "EPM");
        assert_eq!(Epm::parse(&frame.fields), expected());
    }
}
