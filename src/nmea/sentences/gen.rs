use crate::nmea::field::{FieldReader, FieldWriter, NmeaEncodable};

/// GEN - Generic binary information.
///
/// Wire layout: IEC 61162-1:2024 §8.3.40. A conforming frame carries up to
/// eight consecutive 16-bit words. Their application-specific meaning is
/// defined by the sender.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Gen {
    /// Four-digit hexadecimal address of the first word.
    pub index: Option<String>,
    /// Optional UTC timestamp in the transmitted form.
    pub time: Option<String>,
    /// Hexadecimal words in address order. An empty string represents a null
    /// word and retains its address slot.
    pub data: Vec<String>,
}

impl Gen {
    /// Parse decoded fields, preserving the position of each data word.
    pub fn parse(fields: &[&str]) -> Self {
        let mut r = FieldReader::new(fields);
        let index = r.string();
        let time = r.string();
        let data = fields
            .iter()
            .skip(2)
            .map(|field| (*field).to_string())
            .collect();
        Self { index, time, data }
    }
}

impl Gen {
    fn write_fields(&self, w: &mut FieldWriter<'_>) {
        w.string(self.index.as_deref());
        w.string(self.time.as_deref());
        for field in &self.data {
            w.string(Some(field));
        }
    }
}

impl NmeaEncodable for Gen {
    const SENTENCE_TYPE: &str = "GEN";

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

    // Published example from IEC 61162-1:2024, §8.3.40.
    const FIXTURE: &str = "$VRGEN,0000,011200.00,0123,4567,89AB,CDEF,0123,4567,89AB,CDEF*64";

    #[test]
    fn gen_empty() {
        assert_eq!(Gen::parse(&[]), Gen::default());
    }

    #[test]
    fn gen_encode_roundtrip() {
        let original = Gen {
            index: Some("000A".into()),
            time: None,
            data: vec!["0123".into(), String::new(), "4567".into()],
        };
        assert_eq!(original.encode().expect("encode fields"), ["000A", "", "0123", "", "4567"]);
        let encoded = original.to_sentence("VR").expect("encode GEN");
        let frame = parse_frame(&encoded).expect("decode GEN");
        assert_eq!(Gen::parse(&frame.fields), original);
    }

    #[test]
    fn gen_values_iec() {
        let frame = parse_frame(FIXTURE)
            .expect("valid GEN");
        let generic = Gen::parse(&frame.fields);
        assert_eq!(generic.index.as_deref(), Some("0000"));
        assert_eq!(generic.time.as_deref(), Some("011200.00"));
        assert_eq!(
            generic.data,
            [
                "0123", "4567", "89AB", "CDEF", "0123", "4567", "89AB", "CDEF"
            ]
        );
    }
}
