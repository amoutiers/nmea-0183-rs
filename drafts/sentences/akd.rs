use crate::nmea::field::{FieldReader, FieldWriter, NmeaEncodable};

/// AKD - Detailed alarm acknowledgement.
///
/// Wire layout: IEC 61162-1:2024 §8.3.11.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Akd {
    /// UTC time of acknowledgement.
    pub time_utc: Option<String>,
    /// System identifier from the acknowledged ALA.
    pub alarm_system: Option<String>,
    /// Subsystem identifier from the acknowledged ALA.
    pub alarm_subsystem: Option<String>,
    /// Equipment instance from the acknowledged ALA.
    pub alarm_instance: Option<u8>,
    /// Alarm type from the acknowledged ALA.
    pub alarm_type: Option<u16>,
    /// System sending the acknowledgement.
    pub acknowledging_system: Option<String>,
    /// Subsystem sending the acknowledgement.
    pub acknowledging_subsystem: Option<String>,
    /// Equipment instance sending the acknowledgement.
    pub acknowledging_instance: Option<u8>,
}

impl Akd {
    /// Parse decoded frame fields. Missing or malformed fields become None where applicable.
    pub fn parse(fields: &[&str]) -> Self {
        let mut r = FieldReader::new(fields);
        Self {
            time_utc: r.string(),
            alarm_system: r.string(),
            alarm_subsystem: r.string(),
            alarm_instance: r.u8(),
            alarm_type: r.u16(),
            acknowledging_system: r.string(),
            acknowledging_subsystem: r.string(),
            acknowledging_instance: r.u8(),
        }
    }
}

impl NmeaEncodable for Akd {
    const SENTENCE_TYPE: &str = "AKD";

    fn encode(&self) -> Result<Vec<String>, crate::EncodeError> {
        let mut w = FieldWriter::new();
        w.string(self.time_utc.as_deref());
        w.string(self.alarm_system.as_deref());
        w.string(self.alarm_subsystem.as_deref());
        w.string(
            self.alarm_instance
                .map(|value| format!("{value:02}"))
                .as_deref(),
        );
        w.string(
            self.alarm_type
                .map(|value| format!("{value:03}"))
                .as_deref(),
        );
        w.string(self.acknowledging_system.as_deref());
        w.string(self.acknowledging_subsystem.as_deref());
        w.string(
            self.acknowledging_instance
                .map(|value| format!("{value:02}"))
                .as_deref(),
        );
        w.finish()
    }
}
