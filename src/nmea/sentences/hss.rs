use crate::nmea::field::{FieldReader, FieldWriter, NmeaEncodable};

/// HSS - Hull stress measurement.
///
/// Wire layout: IEC 61162-1:2024 §8.3.57.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Hss {
    /// Measurement location identifier.
    pub measurement_point_id: Option<String>,
    /// Measurement in the equipment-defined unit.
    pub measurement: Option<f32>,
    /// Measurement validity, A or V.
    pub status: Option<char>,
}

impl Hss {
    /// Parse decoded frame fields. Missing or malformed fields become None where applicable.
    pub fn parse(fields: &[&str]) -> Self {
        let mut r = FieldReader::new(fields);
        Self {
            measurement_point_id: r.string(),
            measurement: r.f32(),
            status: r.char(),
        }
    }
}

impl Hss {
    fn write_fields(&self, w: &mut FieldWriter<'_>) {
        w.string(self.measurement_point_id.as_deref());
        w.f32(self.measurement);
        w.char(self.status);
    }
}

impl NmeaEncodable for Hss {
    const SENTENCE_TYPE: &str = "HSS";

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

    // Synthetic fixture based on IEC 61162-1:2024 §8.3.57.
    const FIXTURE: &str = "$IIHSS,PORT1,-25.75,A*0B";

    fn expected() -> Hss {
        Hss {
            measurement_point_id: Some("PORT1".into()),
            measurement: Some(-25.75),
            status: Some('A'),
        }
    }

    #[test]
    fn hss_empty() {
        assert_eq!(Hss::parse(&[]), Hss::default());
        let encoded = Hss::default()
            .to_sentence("II")
            .expect("encode empty fields");
        let frame = parse_frame(&encoded).expect("parse empty frame");
        assert_eq!(Hss::parse(&frame.fields), Hss::default());
    }

    #[test]
    fn hss_encode_roundtrip() {
        let original = expected();
        let encoded = original.to_sentence("II").expect("encode");
        assert_eq!(encoded.trim_end(), FIXTURE);
        let frame = parse_frame(&encoded).expect("parse encoded frame");
        assert_eq!(Hss::parse(&frame.fields), original);
    }

    #[test]
    fn hss_values_synthetic() {
        let frame = parse_frame(FIXTURE).expect("fixture checksum");
        assert_eq!(frame.sentence_type, "HSS");
        assert_eq!(Hss::parse(&frame.fields), expected());
        assert_eq!(expected().encode().expect("encode fields"), frame.fields);
    }
}
