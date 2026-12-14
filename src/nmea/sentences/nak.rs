use crate::nmea::field::{FieldReader, FieldWriter, NmeaEncodable};

/// NAK negative acknowledgement.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Nak {
    pub talker_id: Option<String>,
    pub formatter: Option<String>,
    pub identifier: Option<String>,
    pub reason: Option<String>,
    pub text: Option<String>,
}

impl Nak {
    pub fn parse(fields: &[&str]) -> Self {
        let mut r = FieldReader::new(fields);
        Self {
            talker_id: r.string(),
            formatter: r.string(),
            identifier: r.string(),
            reason: r.string(),
            text: r.string(),
        }
    }
}

impl Nak {
    fn write_fields(&self, w: &mut FieldWriter<'_>) {
        w.string(self.talker_id.as_deref());
        w.string(self.formatter.as_deref());
        w.string(self.identifier.as_deref());
        w.string(self.reason.as_deref());
        w.string(self.text.as_deref());
    }
}

impl NmeaEncodable for Nak {
    const SENTENCE_TYPE: &'static str = "NAK";
    fn encode(&self) -> Result<Vec<String>, crate::EncodeError> {
        let mut w = FieldWriter::new();
        self.write_fields(&mut w);
        w.finish()
    }

    fn to_sentence_into(&self, talker: &str, out: &mut String) -> Result<(), crate::EncodeError> {
        crate::nmea::field::encode_wire_into::<Self>(talker, out, |w| self.write_fields(w))
    }
}
