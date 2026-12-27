use crate::nmea::field::{FieldReader, FieldWriter, NmeaEncodable};

/// HCR - Heading correction report.
///
/// Wire layout: IEC 61162-1:2024 §8.3.50.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Hcr {
    /// True heading in degrees identifying the related THS measurement.
    pub heading_true_deg: Option<f32>,
    /// Heading source mode.
    pub mode: Option<char>,
    /// Corrections applied to the heading.
    pub correction_state: Option<char>,
    /// Signed correction in degrees with one decimal place.
    pub correction_deg: Option<f32>,
}

impl Hcr {
    /// Parse decoded frame fields. Missing or malformed fields become None where applicable.
    pub fn parse(fields: &[&str]) -> Self {
        let mut r = FieldReader::new(fields);
        Self {
            heading_true_deg: r.f32(),
            mode: r.char(),
            correction_state: r.char(),
            correction_deg: r.f32(),
        }
    }
}

impl Hcr {
    fn write_fields(&self, w: &mut FieldWriter<'_>) {
        w.f32(self.heading_true_deg);
        w.char(self.mode);
        w.char(self.correction_state);
        w.f32_one_decimal(self.correction_deg);
    }
}

impl NmeaEncodable for Hcr {
    const SENTENCE_TYPE: &str = "HCR";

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

    // Synthetic fixture based on IEC 61162-1:2024 §8.3.50.
    const FIXTURE: &str = "$HEHCR,123.5,A,S,-2.0*6C";

    fn expected() -> Hcr {
        Hcr {
            heading_true_deg: Some(123.5),
            mode: Some('A'),
            correction_state: Some('S'),
            correction_deg: Some(-2.0),
        }
    }

    #[test]
    fn hcr_empty() {
        assert_eq!(Hcr::parse(&[]), Hcr::default());
        let encoded = Hcr::default()
            .to_sentence("HE")
            .expect("encode empty fields");
        let frame = parse_frame(&encoded).expect("parse empty frame");
        assert_eq!(Hcr::parse(&frame.fields), Hcr::default());
    }

    #[test]
    fn hcr_encode_roundtrip() {
        let original = expected();
        let encoded = original.to_sentence("HE").expect("encode");
        assert_eq!(encoded.trim_end(), FIXTURE);
        let frame = parse_frame(&encoded).expect("parse encoded frame");
        assert_eq!(Hcr::parse(&frame.fields), original);
    }

    #[test]
    fn hcr_no_correction_synthetic() {
        // Synthetic fixture based on IEC 61162-1:2024 §8.3.50.
        let fixture = "$HEHCR,123.5,A,N,*70";
        let frame = parse_frame(fixture).expect("fixture checksum");
        let expected = Hcr {
            heading_true_deg: Some(123.5),
            mode: Some('A'),
            correction_state: Some('N'),
            correction_deg: None,
        };
        assert_eq!(Hcr::parse(&frame.fields), expected);
        let encoded = expected.to_sentence("HE").expect("encode");
        assert_eq!(encoded.trim_end(), fixture);
    }

    #[test]
    fn hcr_normalizes_negative_zero() {
        let source = Hcr { correction_deg: Some(-0.0), ..expected() };
        let encoded = source.to_sentence("HE").expect("encode negative zero");
        let frame = parse_frame(&encoded).expect("frame");
        assert_eq!(frame.fields[3], "0.0");
    }

    #[test]
    fn hcr_rejects_non_finite_correction() {
        let invalid = Hcr {
            correction_deg: Some(f32::INFINITY),
            ..expected()
        };
        let error = Err(crate::EncodeError::NonFiniteNumber);
        assert_eq!(invalid.encode().map(|_| ()), error);
        let mut out = String::new();
        assert_eq!(invalid.to_sentence_into("HE", &mut out), error);
    }

    #[test]
    fn hcr_values_synthetic() {
        let frame = parse_frame(FIXTURE).expect("fixture checksum");
        assert_eq!(frame.sentence_type, "HCR");
        assert_eq!(Hcr::parse(&frame.fields), expected());
        assert_eq!(expected().encode().expect("encode fields"), frame.fields);
    }
}
