use crate::nmea::field::{FieldReader, FieldWriter, NmeaEncodable};

/// LRF - AIS long-range function.
///
/// Wire layout: IEC 61162-1:2024 §8.3.62.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Lrf {
    /// Sequence number shared with the interrogation.
    pub sequence: Option<u8>,
    /// MMSI of the requestor.
    pub requestor_mmsi: Option<String>,
    /// Name of the requestor.
    pub requestor_name: Option<String>,
    /// Letters identifying the information requested.
    pub requested_functions: Option<String>,
    /// One status character per function, empty in a request.
    pub reply_status: Option<String>,
}

impl Lrf {
    /// Parse decoded frame fields. Missing or malformed fields become None where applicable.
    pub fn parse(fields: &[&str]) -> Self {
        let mut r = FieldReader::new(fields);
        Self {
            sequence: r.u8(),
            requestor_mmsi: r.string(),
            requestor_name: r.string(),
            requested_functions: r.string(),
            reply_status: r.string(),
        }
    }
}

impl Lrf {
    fn write_fields(&self, w: &mut FieldWriter<'_>) {
        w.u8(self.sequence);
        w.string(self.requestor_mmsi.as_deref());
        w.string(self.requestor_name.as_deref());
        w.string(self.requested_functions.as_deref());
        w.string(self.reply_status.as_deref());
    }
}

impl NmeaEncodable for Lrf {
    const SENTENCE_TYPE: &str = "LRF";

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

    // Synthetic fixture based on IEC 61162-1:2024 §8.3.62.
    const FIXTURE: &str = "$AILRF,6,003123456,TEST SHIP,ABCEF,22342*3C";

    fn expected() -> Lrf {
        Lrf {
            sequence: Some(6),
            requestor_mmsi: Some("003123456".into()),
            requestor_name: Some("TEST SHIP".into()),
            requested_functions: Some("ABCEF".into()),
            reply_status: Some("22342".into()),
        }
    }

    #[test]
    fn lrf_empty() {
        assert_eq!(Lrf::parse(&[]), Lrf::default());
        assert_eq!(Lrf::parse(&[""; 5]), Lrf::default());
        let encoded = Lrf::default()
            .to_sentence("AI")
            .expect("encode empty fields");
        let frame = parse_frame(&encoded).expect("parse empty frame");
        assert_eq!(Lrf::parse(&frame.fields), Lrf::default());
    }

    #[test]
    fn lrf_encode_roundtrip() {
        let original = expected();
        let encoded = original.to_sentence("AI").expect("encode");
        assert_eq!(encoded.trim_end(), FIXTURE);
        let frame = parse_frame(&encoded).expect("parse encoded frame");
        assert_eq!(Lrf::parse(&frame.fields), original);
    }

    #[test]
    fn lrf_request_synthetic() {
        // Synthetic fixture based on IEC 61162-1:2024 §8.3.62.
        let fixture = "$AILRF,6,003123456,TEST SHIP,ABCEF,*09";
        let frame = parse_frame(fixture).expect("fixture checksum");
        let expected = Lrf {
            sequence: Some(6),
            requestor_mmsi: Some("003123456".into()),
            requestor_name: Some("TEST SHIP".into()),
            requested_functions: Some("ABCEF".into()),
            reply_status: None,
        };
        assert_eq!(Lrf::parse(&frame.fields), expected);
        let encoded = expected.to_sentence("AI").expect("encode");
        assert_eq!(encoded.trim_end(), fixture);
    }

    #[test]
    fn lrf_values_synthetic() {
        let frame = parse_frame(FIXTURE).expect("fixture checksum");
        assert_eq!(frame.sentence_type, "LRF");
        assert_eq!(Lrf::parse(&frame.fields), expected());
        assert_eq!(expected().encode().expect("encode fields"), frame.fields);
    }
}
