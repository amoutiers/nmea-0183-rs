use crate::nmea::field::{FieldReader, FieldWriter, NmeaEncodable};

/// AKD - Detailed alarm acknowledgement.
///
/// Wire layout: IEC 61162-1:2024 §8.3.11.
/// The alarm identifiers repeat the corresponding fields of the acknowledged ALA.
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

impl Akd {
    fn write_fields(&self, w: &mut FieldWriter<'_>) {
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
    }
}

impl NmeaEncodable for Akd {
    const SENTENCE_TYPE: &str = "AKD";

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

    // Synthetic fixture based on IEC 61162-1:2024 §8.3.11.
    const FIXTURE: &str = "$FRAKD,120102.25,FR,OT,02,005,FR,CP,07*4B";

    fn expected() -> Akd {
        Akd {
            time_utc: Some("120102.25".into()),
            alarm_system: Some("FR".into()),
            alarm_subsystem: Some("OT".into()),
            alarm_instance: Some(2),
            alarm_type: Some(5),
            acknowledging_system: Some("FR".into()),
            acknowledging_subsystem: Some("CP".into()),
            acknowledging_instance: Some(7),
        }
    }

    #[test]
    fn akd_empty() {
        assert_eq!(Akd::parse(&[]), Akd::default());
        let encoded = Akd::default()
            .to_sentence("FR")
            .expect("encode empty fields");
        let frame = parse_frame(&encoded).expect("parse empty frame");
        assert_eq!(Akd::parse(&frame.fields), Akd::default());
    }

    #[test]
    fn akd_encode_roundtrip() {
        let original = expected();
        let encoded = original.to_sentence("FR").expect("encode");
        assert_eq!(encoded.trim_end(), FIXTURE);
        let frame = parse_frame(&encoded).expect("parse encoded frame");
        assert_eq!(Akd::parse(&frame.fields), original);
    }

    #[test]
    fn akd_values_synthetic() {
        let frame = parse_frame(FIXTURE).expect("fixture checksum");
        assert_eq!(frame.sentence_type, "AKD");
        assert_eq!(Akd::parse(&frame.fields), expected());
    }

    #[test]
    fn akd_without_acknowledging_device_synthetic() {
        // Synthetic fixture based on IEC 61162-1:2024 §8.3.11.
        let fixture = "$FRAKD,,FR,OT,02,005,,,*62";
        let frame = parse_frame(fixture).expect("fixture checksum");
        let expected = Akd {
            time_utc: None,
            alarm_system: Some("FR".into()),
            alarm_subsystem: Some("OT".into()),
            alarm_instance: Some(2),
            alarm_type: Some(5),
            acknowledging_system: None,
            acknowledging_subsystem: None,
            acknowledging_instance: None,
        };
        assert_eq!(Akd::parse(&frame.fields), expected);
        let encoded = expected.to_sentence("FR").expect("encode");
        assert_eq!(encoded.trim_end(), fixture);
    }
}
