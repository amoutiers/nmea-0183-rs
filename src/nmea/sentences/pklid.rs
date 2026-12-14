use crate::nmea::field::{FieldReader, FieldWriter, NmeaEncodable};

/// PKLID — Kenwood Unit Identification (Long format).
///
/// Proprietary Kenwood sentence.
/// Wire: `$PKLID,version,fleet,unit_id,status,extension`
///
/// Proprietary sentence: `parse_frame` sets `talker = ""`, `sentence_type = "PKLID"`.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Pklid {
    /// Protocol version.
    pub version: Option<String>,
    /// Fleet identifier.
    pub fleet: Option<String>,
    /// Unit identifier.
    pub unit_id: Option<String>,
    /// Status.
    pub status: Option<String>,
    /// Extension data.
    pub extension: Option<String>,
}

impl Pklid {
    /// Parse fields from a decoded NMEA frame.
    /// Missing or malformed fields become `None` in the returned value.
    pub fn parse(fields: &[&str]) -> Self {
        let mut r = FieldReader::new(fields);
        let version = r.string();
        let fleet = r.string();
        let unit_id = r.string();
        let status = r.string();
        let extension = r.string();
        Self {
            version,
            fleet,
            unit_id,
            status,
            extension,
        }
    }
}

impl Pklid {
    fn write_fields(&self, w: &mut FieldWriter<'_>) {
        w.string(self.version.as_deref());
        w.string(self.fleet.as_deref());
        w.string(self.unit_id.as_deref());
        w.string(self.status.as_deref());
        w.string(self.extension.as_deref());
    }
}

impl NmeaEncodable for Pklid {
    const SENTENCE_TYPE: &str = "PKLID";
    const PROPRIETARY: bool = true;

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
    fn pklid_empty() {
        let s = Pklid {
            version: None,
            fleet: None,
            unit_id: None,
            status: None,
            extension: None,
        }
        .to_sentence("").expect("encode");
        let f = parse_frame(s.trim()).expect("valid");
        let p = Pklid::parse(&f.fields);
        assert!(p.version.is_none());
        assert!(p.extension.is_none());
    }

    #[test]
    fn pklid_encode_roundtrip() {
        let original = Pklid {
            version: Some("00".to_string()),
            fleet: Some("100".to_string()),
            unit_id: Some("2000".to_string()),
            status: Some("15".to_string()),
            extension: Some("00".to_string()),
        };
        let sentence = original.to_sentence("").expect("encode");
        let frame = parse_frame(sentence.trim()).expect("re-parse");
        let parsed = Pklid::parse(&frame.fields);
        assert_eq!(original, parsed);
    }

    #[test]
    fn pklid_kenwood_gonmea() {
        let f = parse_frame("$PKLID,00,100,2000,15,00,*6D").expect("valid PKLID");
        let p = Pklid::parse(&f.fields);
        assert_eq!(p.version, Some("00".to_string()));
        assert_eq!(p.fleet, Some("100".to_string()));
        assert_eq!(p.unit_id, Some("2000".to_string()));
        assert_eq!(p.status, Some("15".to_string()));
        assert_eq!(p.extension, Some("00".to_string()));
    }
}
