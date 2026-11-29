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

impl NmeaEncodable for Hcr {
    const SENTENCE_TYPE: &str = "HCR";

    fn encode(&self) -> Result<Vec<String>, crate::EncodeError> {
        if self.correction_deg.is_some_and(|value| !value.is_finite()) {
            return Err(crate::EncodeError::NonFiniteNumber);
        }
        let mut w = FieldWriter::new();
        w.f32(self.heading_true_deg);
        w.char(self.mode);
        w.char(self.correction_state);
        w.string(
            self.correction_deg
                .map(|value| if value == 0.0 { 0.0 } else { value })
                .map(|value| format!("{value:.1}"))
                .as_deref(),
        );
        w.finish()
    }
}
