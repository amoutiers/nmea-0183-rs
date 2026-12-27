use crate::nmea::field::{FieldReader, FieldWriter, NmeaEncodable};

/// GIR: GNSS target integrity risk associated with a GFA fix.
///
/// Provisional layout from S.BIC, slide 4. Preserve fields 5 and 7 verbatim
/// until the definitions in notes 5 and 7 are available.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Gir {
    /// Sequence number linking this report to GFA (0 to 9999).
    pub sequence_number: Option<u16>,
    /// Horizontal alert limit in meters.
    pub horizontal_alert_limit: Option<f64>,
    /// Vertical alert limit in meters.
    pub vertical_alert_limit: Option<f32>,
    /// Three-dimensional alert limit in meters.
    pub alert_limit_3d: Option<f32>,
    /// Integrity risk period, raw code.
    pub integrity_risk_period: Option<String>,
    /// Target integrity risk scale factor.
    pub risk_scale_factor: Option<f32>,
    /// Target integrity risk exponent, raw code.
    pub risk_exponent: Option<String>,
    /// Time to alert in seconds.
    pub time_to_alert: Option<f32>,
}

impl Gir {
    /// Read the eight positional fields without applying range checks.
    pub fn parse(fields: &[&str]) -> Self {
        let mut r = FieldReader::new(fields);
        Self {
            sequence_number: r.u16(),
            horizontal_alert_limit: r.f64(),
            vertical_alert_limit: r.f32(),
            alert_limit_3d: r.f32(),
            integrity_risk_period: r.string(),
            risk_scale_factor: r.f32(),
            risk_exponent: r.string(),
            time_to_alert: r.f32(),
        }
    }
}

impl NmeaEncodable for Gir {
    const SENTENCE_TYPE: &str = "GIR";

    fn encode(&self) -> Result<Vec<String>, crate::EncodeError> {
        let mut w = FieldWriter::new();
        w.u16(self.sequence_number);
        w.f64(self.horizontal_alert_limit);
        w.f32(self.vertical_alert_limit);
        w.f32(self.alert_limit_3d);
        w.string(self.integrity_risk_period.as_deref());
        w.f32(self.risk_scale_factor);
        w.string(self.risk_exponent.as_deref());
        w.f32(self.time_to_alert);
        w.finish()
    }
}
