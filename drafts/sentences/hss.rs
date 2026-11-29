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

impl NmeaEncodable for Hss {
    const SENTENCE_TYPE: &str = "HSS";

    fn encode(&self) -> Result<Vec<String>, crate::EncodeError> {
        let mut w = FieldWriter::new();
        w.string(self.measurement_point_id.as_deref());
        w.f32(self.measurement);
        w.char(self.status);
        w.finish()
    }
}
