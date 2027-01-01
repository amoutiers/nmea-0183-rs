use crate::nmea::field::{FieldReader, FieldWriter, NmeaEncodable};

/// ACN — Alert Command.
///
/// Wire: `time,manufacturer,alert_id,instance,command,state`
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Acn {
    /// Time of message.
    pub time: Option<String>,
    /// Manufacturer mnemonic code.
    pub manufacturer: Option<String>,
    /// Alert identifier.
    pub alert_id: Option<String>,
    /// Alert instance (1 to 999999).
    pub instance: Option<u32>,
    /// Alert command ('A'=acknowledge, 'Q'=request, 'O'=responsibility transfer,
    /// 'S'=silence).
    pub command: Option<char>,
    /// Sentence status flag: always 'C' (command).
    pub state: Option<char>,
}

impl Acn {
    /// Parse fields from a decoded NMEA frame.
    /// Missing or malformed fields become `None` in the returned value.
    pub fn parse(fields: &[&str]) -> Self {
        let mut r = FieldReader::new(fields);
        let time = r.string();
        let manufacturer = r.string();
        let alert_id = r.string();
        let instance = r.u32();
        let command = r.char();
        let state = r.char();
        Self {
            time,
            manufacturer,
            alert_id,
            instance,
            command,
            state,
        }
    }
}

impl Acn {
    fn write_fields(&self, w: &mut FieldWriter<'_>) {
        w.string(self.time.as_deref());
        w.string(self.manufacturer.as_deref());
        w.string(self.alert_id.as_deref());
        w.u32(self.instance);
        w.char(self.command);
        w.char(self.state);
    }
}

impl NmeaEncodable for Acn {
    const SENTENCE_TYPE: &str = "ACN";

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
    fn acn_empty() {
        let s = Acn {
            time: None,
            manufacturer: None,
            alert_id: None,
            instance: None,
            command: None,
            state: None,
        }
        .to_sentence("RA").expect("encode");
        let f = parse_frame(s.trim()).expect("valid");
        let a = Acn::parse(&f.fields);
        assert!(a.time.is_none());
        assert!(a.command.is_none());
    }

    #[test]
    fn acn_encode_roundtrip() {
        let original = Acn {
            time: Some("220516".to_string()),
            manufacturer: Some("TCK".to_string()),
            alert_id: Some("002".to_string()),
            instance: Some(1),
            command: Some('A'),
            state: Some('C'),
        };
        let sentence = original.to_sentence("RA").expect("encode");
        let frame = parse_frame(sentence.trim()).expect("re-parse");
        let parsed = Acn::parse(&frame.fields);
        assert_eq!(original, parsed);
    }

    #[test]
    fn acn_instance_above_255_synthetic() {
        let line = "$RAACN,220516,TCK,002,999999,A,C*31";
        let frame = parse_frame(line).expect("valid");
        let a = Acn::parse(&frame.fields);
        assert_eq!(a.instance, Some(999_999));
        assert_eq!(a.to_sentence("RA").expect("encode").trim(), line);
    }

    #[test]
    fn acn_raacn_gonmea() {
        let frame = parse_frame("$RAACN,220516,TCK,002,1,A,C*00").expect("valid");
        let a = Acn::parse(&frame.fields);
        assert_eq!(a.time.as_deref(), Some("220516"));
        assert_eq!(a.manufacturer.as_deref(), Some("TCK"));
        assert_eq!(a.alert_id.as_deref(), Some("002"));
        assert_eq!(a.instance, Some(1));
        assert_eq!(a.command, Some('A'));
        assert_eq!(a.state, Some('C'));
    }
}
