use crate::nmea::field::{FieldReader, FieldWriter, NmeaEncodable};

/// WAT - Water level and leakage detection.
///
/// Wire layout: IEC 61162-1:2024 §8.3.123.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Wat {
    /// Section status (S), detector status (E), or system fault (F).
    pub message_type: Option<char>,
    /// UTC time when the report was valid.
    pub time_utc: Option<String>,
    /// Water detection system type.
    pub system: Option<String>,
    /// First equipment-defined location code.
    pub location1: Option<String>,
    /// Second equipment-defined location code.
    pub location2: Option<String>,
    /// Detector number for E or number of detectors for S.
    pub point_or_count: Option<u16>,
    /// Alarm status for an individual detector.
    pub alarm_condition: Option<char>,
    /// Normal or override setting, when reported.
    pub override_setting: Option<char>,
    /// Description or detector tag as transmitted.
    pub description: Option<String>,
}

impl Wat {
    /// Parse decoded frame fields. Missing or malformed fields become None where applicable.
    pub fn parse(fields: &[&str]) -> Self {
        let mut r = FieldReader::new(fields);
        Self {
            message_type: r.char(),
            time_utc: r.string(),
            system: r.string(),
            location1: r.string(),
            location2: r.string(),
            point_or_count: r.u16(),
            alarm_condition: r.char(),
            override_setting: r.char(),
            description: r.string(),
        }
    }
}

impl NmeaEncodable for Wat {
    const SENTENCE_TYPE: &str = "WAT";

    fn encode(&self) -> Result<Vec<String>, crate::EncodeError> {
        let mut w = FieldWriter::new();
        w.char(self.message_type);
        w.string(self.time_utc.as_deref());
        w.string(self.system.as_deref());
        w.string(self.location1.as_deref());
        w.string(self.location2.as_deref());
        w.string(
            self.point_or_count
                .map(|value| format!("{value:03}"))
                .as_deref(),
        );
        w.char(self.alarm_condition);
        w.char(self.override_setting);
        w.string(self.description.as_deref());
        w.finish()
    }
}
