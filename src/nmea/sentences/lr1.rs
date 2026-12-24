use crate::nmea::field::{FieldReader, FieldWriter, NmeaEncodable};

/// LR1 - First AIS long-range reply.
///
/// Wire layout: IEC 61162-1:2024 §8.3.59.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Lr1 {
    /// Interrogation sequence number.
    pub sequence: Option<u8>,
    /// MMSI of the responder.
    pub responder_mmsi: Option<String>,
    /// MMSI of the requestor and destination of this reply.
    pub requestor_mmsi: Option<String>,
    /// Ship name as transmitted, including any wire escapes.
    pub ship_name: Option<String>,
    /// Radio call sign as transmitted.
    pub call_sign: Option<String>,
    /// Nine-digit IMO field as transmitted.
    pub imo_number: Option<String>,
}

impl Lr1 {
    /// Parse decoded frame fields. Missing or malformed fields become None where applicable.
    pub fn parse(fields: &[&str]) -> Self {
        let mut r = FieldReader::new(fields);
        Self {
            sequence: r.u8(),
            responder_mmsi: r.string(),
            requestor_mmsi: r.string(),
            ship_name: r.string(),
            call_sign: r.string(),
            imo_number: r.string(),
        }
    }
}

impl Lr1 {
    fn write_fields(&self, w: &mut FieldWriter<'_>) {
        w.u8(self.sequence);
        w.string(self.responder_mmsi.as_deref());
        w.string(self.requestor_mmsi.as_deref());
        w.string(self.ship_name.as_deref());
        w.string(self.call_sign.as_deref());
        w.string(self.imo_number.as_deref());
    }
}

impl NmeaEncodable for Lr1 {
    const SENTENCE_TYPE: &str = "LR1";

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

    // Synthetic fixture based on IEC 61162-1:2024 §8.3.59.
    const FIXTURE: &str = "$AILR1,6,003123456,000111222,TEST SHIP,TEST123,001234567*34";

    fn expected() -> Lr1 {
        Lr1 {
            sequence: Some(6),
            responder_mmsi: Some("003123456".into()),
            requestor_mmsi: Some("000111222".into()),
            ship_name: Some("TEST SHIP".into()),
            call_sign: Some("TEST123".into()),
            imo_number: Some("001234567".into()),
        }
    }

    #[test]
    fn lr1_empty() {
        assert_eq!(Lr1::parse(&[]), Lr1::default());
        assert_eq!(Lr1::parse(&[""; 6]), Lr1::default());
        let encoded = Lr1::default()
            .to_sentence("AI")
            .expect("encode empty fields");
        let frame = parse_frame(&encoded).expect("parse empty frame");
        assert_eq!(Lr1::parse(&frame.fields), Lr1::default());
    }

    #[test]
    fn lr1_encode_roundtrip() {
        let original = expected();
        let encoded = original.to_sentence("AI").expect("encode");
        assert_eq!(encoded.trim_end(), FIXTURE);
        let frame = parse_frame(&encoded).expect("parse encoded frame");
        assert_eq!(Lr1::parse(&frame.fields), original);
    }

    #[test]
    fn lr1_no_ship_details_synthetic() {
        // Synthetic fixture based on IEC 61162-1:2024 §8.3.59.
        let fixture = "$AILR1,6,003123456,000111222,,,*16";
        let frame = parse_frame(fixture).expect("fixture checksum");
        let expected = Lr1 {
            sequence: Some(6),
            responder_mmsi: Some("003123456".into()),
            requestor_mmsi: Some("000111222".into()),
            ship_name: None,
            call_sign: None,
            imo_number: None,
        };
        assert_eq!(Lr1::parse(&frame.fields), expected);
        let encoded = expected.to_sentence("AI").expect("encode");
        assert_eq!(encoded.trim_end(), fixture);
    }

    #[test]
    fn lr1_values_synthetic() {
        let frame = parse_frame(FIXTURE).expect("fixture checksum");
        assert_eq!(frame.sentence_type, "LR1");
        assert_eq!(Lr1::parse(&frame.fields), expected());
        assert_eq!(expected().encode().expect("encode fields"), frame.fields);
    }
}
