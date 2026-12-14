use crate::nmea::field::{FieldReader, FieldWriter, NmeaEncodable};

/// SPW security password sentence. Passwords are transmitted as plain text.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Spw {
    pub protected_sentence: Option<String>,
    pub identifier: Option<String>,
    pub password_level: Option<u8>,
    pub password: Option<String>,
}

impl Spw {
    pub fn parse(fields: &[&str]) -> Self {
        let mut r = FieldReader::new(fields);
        Self {
            protected_sentence: r.string(),
            identifier: r.string(),
            password_level: r.u8(),
            password: r.string(),
        }
    }
}

impl Spw {
    fn write_fields(&self, w: &mut FieldWriter<'_>) {
        w.string(self.protected_sentence.as_deref());
        w.string(self.identifier.as_deref());
        w.u8(self.password_level);
        w.string(self.password.as_deref());
    }
}

impl NmeaEncodable for Spw {
    const SENTENCE_TYPE: &'static str = "SPW";
    fn encode(&self) -> Result<Vec<String>, crate::EncodeError> {
        let mut w = FieldWriter::new();
        self.write_fields(&mut w);
        w.finish()
    }

    fn to_sentence_into(&self, talker: &str, out: &mut String) -> Result<(), crate::EncodeError> {
        crate::nmea::field::encode_wire_into::<Self>(talker, out, |w| self.write_fields(w))
    }
}
