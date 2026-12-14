use crate::nmea::field::{FieldReader, FieldWriter, NmeaEncodable};

/// EPV - Command or report an equipment property value.
///
/// Wire layout: IEC 61162-1:2024 §8.3.33. Property definitions depend on the
/// equipment standard. The value is kept in its wire-escaped form.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Epv {
    /// Configuration command (C) or status report (R).
    pub status: Option<char>,
    /// Talker ID of the destination in a command, or of the reporting equipment.
    pub equipment_type: Option<String>,
    /// Equipment-specific identifier, such as a zero-padded MMSI.
    pub equipment_id: Option<String>,
    /// Numeric property identifier defined by the equipment standard.
    pub property_id: Option<u32>,
    /// Configuration value as transmitted, including any wire escapes.
    pub value: Option<String>,
}

impl Epv {
    /// Parse decoded fields. Missing or malformed fields become `None`.
    pub fn parse(fields: &[&str]) -> Self {
        let mut r = FieldReader::new(fields);
        Self {
            status: r.char(),
            equipment_type: r.string(),
            equipment_id: r.string(),
            property_id: r.u32(),
            value: r.string(),
        }
    }
}

impl Epv {
    fn write_fields(&self, w: &mut FieldWriter<'_>) {
        w.char(self.status);
        w.string(self.equipment_type.as_deref());
        w.string(self.equipment_id.as_deref());
        w.u32(self.property_id);
        w.string(self.value.as_deref());
    }
}

impl NmeaEncodable for Epv {
    const SENTENCE_TYPE: &str = "EPV";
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

    // Published response from IEC 61162-1:2024, §8.3.33, example 1.
    const FIXTURE: &str = "$AIEPV,R,AI,503123450,101,38400*05";

    fn expected() -> Epv {
        Epv {
            status: Some('R'),
            equipment_type: Some("AI".into()),
            equipment_id: Some("503123450".into()),
            property_id: Some(101),
            value: Some("38400".into()),
        }
    }

    #[test]
    fn epv_empty() {
        assert_eq!(Epv::parse(&[]), Epv::default());
    }

    #[test]
    fn epv_encode_roundtrip() {
        let original = expected();
        let encoded = original.to_sentence("AI").expect("encode EPV");
        assert_eq!(encoded.trim_end(), FIXTURE);
        let frame = parse_frame(&encoded).expect("decode encoded EPV");
        assert_eq!(Epv::parse(&frame.fields), original);
    }

    #[test]
    fn epv_malformed_property_id_keeps_value() {
        let value = Epv::parse(&["C", "AI", "", "bad", "a^2Cb"]);
        assert_eq!(value.property_id, None);
        assert_eq!(value.equipment_id, None);
        assert_eq!(value.value.as_deref(), Some("a^2Cb"));
    }

    #[test]
    fn epv_values_iec() {
        let frame = parse_frame(FIXTURE).expect("valid EPV");
        assert_eq!(Epv::parse(&frame.fields), expected());
    }
}
