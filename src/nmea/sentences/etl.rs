use crate::nmea::field::{FieldReader, FieldWriter, NmeaEncodable};

/// ETL - Engine telegraph operation status.
///
/// Wire layout: IEC 61162-1:2024 §8.3.34. Callers correlate orders and
/// answer-backs and interpret engine numbering for the installation.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Etl {
    /// UTC time of the condition change.
    pub event_time_utc: Option<String>,
    /// Order (O) or answer-back (A).
    pub message_type: Option<char>,
    /// Engine telegraph position code.
    pub telegraph_position: Option<u8>,
    /// Sub-telegraph position code.
    pub sub_telegraph_position: Option<u8>,
    /// Location from which the telegraph is operated.
    pub operating_location: Option<char>,
    /// Engine or shaft number counted from the centreline.
    pub engine_number: Option<u8>,
}

impl Etl {
    /// Parse decoded frame fields. Missing or malformed fields become None where applicable.
    pub fn parse(fields: &[&str]) -> Self {
        let mut r = FieldReader::new(fields);
        Self {
            event_time_utc: r.string(),
            message_type: r.char(),
            telegraph_position: r.u8(),
            sub_telegraph_position: r.u8(),
            operating_location: r.char(),
            engine_number: r.u8(),
        }
    }
}

impl Etl {
    fn write_fields(&self, w: &mut FieldWriter<'_>) {
        w.string(self.event_time_utc.as_deref());
        w.char(self.message_type);
        w.u16_padded(self.telegraph_position.map(u16::from), 2);
        w.u16_padded(self.sub_telegraph_position.map(u16::from), 2);
        w.char(self.operating_location);
        w.u8(self.engine_number);
    }
}

impl NmeaEncodable for Etl {
    const SENTENCE_TYPE: &str = "ETL";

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

    // Synthetic fixture based on IEC 61162-1:2024 §8.3.34.
    const FIXTURE: &str = "$ETETL,120102.25,O,01,20,P,2*4B";

    fn expected() -> Etl {
        Etl {
            event_time_utc: Some("120102.25".into()),
            message_type: Some('O'),
            telegraph_position: Some(1),
            sub_telegraph_position: Some(20),
            operating_location: Some('P'),
            engine_number: Some(2),
        }
    }

    #[test]
    fn etl_empty() {
        assert_eq!(Etl::parse(&[]), Etl::default());
        let encoded = Etl::default()
            .to_sentence("ET")
            .expect("encode empty fields");
        let frame = parse_frame(&encoded).expect("parse empty frame");
        assert_eq!(Etl::parse(&frame.fields), Etl::default());
    }

    #[test]
    fn etl_encode_roundtrip() {
        let original = expected();
        let encoded = original.to_sentence("ET").expect("encode");
        assert_eq!(encoded.trim_end(), FIXTURE);
        let frame = parse_frame(&encoded).expect("parse encoded frame");
        assert_eq!(original.encode().expect("encode fields"), frame.fields);
        assert_eq!(Etl::parse(&frame.fields), original);
    }

    #[test]
    fn etl_values_synthetic() {
        let frame = parse_frame(FIXTURE).expect("fixture checksum");
        assert_eq!(frame.sentence_type, "ETL");
        assert_eq!(Etl::parse(&frame.fields), expected());
    }
}
