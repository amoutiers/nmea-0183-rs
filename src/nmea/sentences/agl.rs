use crate::nmea::field::{FieldReader, FieldWriter, NmeaEncodable};

/// An entry in a functional alert group.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct AglEntry {
    /// System Function ID of the alert source.
    pub source_sfi: Option<String>,
    /// Manufacturer mnemonic.
    pub manufacturer: Option<String>,
    /// Alert identifier.
    pub alert_id: Option<u32>,
    /// Alert instance, zero for the group header.
    pub instance: Option<u32>,
}

/// AGL - Functional alert group list.
///
/// Wire layout: IEC 61162-1:2024 §8.3.9.
/// This type represents one fragment of a possibly multipart group.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Agl {
    /// Message fragment count.
    pub total_sentences: Option<u8>,
    /// Index in the message.
    pub sentence_number: Option<u8>,
    /// Sequential message identifier.
    pub message_id: Option<u8>,
    /// Alert entries in wire order. The first entry of the message is its group header.
    pub entries: Vec<AglEntry>,
}

impl Agl {
    /// Parse decoded frame fields. Missing or malformed fields become None where applicable.
    pub fn parse(fields: &[&str]) -> Self {
        let mut r = FieldReader::new(fields);
        let entries = fields
            .get(3..)
            .unwrap_or_default()
            .chunks(4)
            .map(|entry| {
                let mut r = FieldReader::new(entry);
                AglEntry {
                    source_sfi: r.string(),
                    manufacturer: r.string(),
                    alert_id: r.u32(),
                    instance: r.u32(),
                }
            })
            .collect();
        Self {
            total_sentences: r.u8(),
            sentence_number: r.u8(),
            message_id: r.u8(),
            entries,
        }
    }
}

impl Agl {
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
        for entry in &self.entries {
            w.string(entry.source_sfi.as_deref());
            w.string(entry.manufacturer.as_deref());
            w.u32(entry.alert_id);
            w.u32(entry.instance);
        }
    }
}

impl NmeaEncodable for Agl {
    const SENTENCE_TYPE: &str = "AGL";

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

    // Synthetic fixture based on IEC 61162-1:2024 §8.3.9.
    const FIXTURE: &str = "$IIAGL,01,01,08,BAM1,ABC,1001,0,,DEF,2002,3*15";

    fn expected() -> Agl {
        Agl {
            total_sentences: Some(1),
            sentence_number: Some(1),
            message_id: Some(8),
            entries: vec![
                AglEntry {
                    source_sfi: Some("BAM1".into()),
                    manufacturer: Some("ABC".into()),
                    alert_id: Some(1001),
                    instance: Some(0),
                },
                AglEntry {
                    source_sfi: None,
                    manufacturer: Some("DEF".into()),
                    alert_id: Some(2002),
                    instance: Some(3),
                },
            ],
        }
    }

    #[test]
    fn agl_empty() {
        assert_eq!(Agl::parse(&[]), Agl::default());
        let encoded = Agl::default()
            .to_sentence("II")
            .expect("encode empty fields");
        let frame = parse_frame(&encoded).expect("parse empty frame");
        assert_eq!(Agl::parse(&frame.fields), Agl::default());
    }

    #[test]
    fn agl_encode_roundtrip() {
        let original = expected();
        let encoded = original.to_sentence("II").expect("encode");
        assert_eq!(encoded.trim_end(), FIXTURE);
        let frame = parse_frame(&encoded).expect("parse encoded frame");
        assert_eq!(Agl::parse(&frame.fields), original);
    }

    #[test]
    fn agl_partial_entry_synthetic() {
        // Synthetic fixture based on IEC 61162-1:2024 §8.3.9.
        let fixture = "$IIAGL,02,02,08,,DEF,2002*05";
        let frame = parse_frame(fixture).expect("fixture checksum");
        let expected = Agl {
            total_sentences: Some(2),
            sentence_number: Some(2),
            message_id: Some(8),
            entries: vec![AglEntry {
                source_sfi: None,
                manufacturer: Some("DEF".into()),
                alert_id: Some(2002),
                instance: None,
            }],
        };
        assert_eq!(Agl::parse(&frame.fields), expected);
        let encoded = expected.to_sentence("II").expect("encode");
        let frame = parse_frame(&encoded).expect("parse padded group");
        assert_eq!(Agl::parse(&frame.fields), expected);
    }

    #[test]
    fn agl_values_synthetic() {
        let frame = parse_frame(FIXTURE).expect("fixture checksum");
        assert_eq!(frame.sentence_type, "AGL");
        assert_eq!(Agl::parse(&frame.fields), expected());
    }
}
