use crate::nmea::field::{FieldReader, FieldWriter, NmeaEncodable};

/// ETL - Engine telegraph operation status.
///
/// Wire layout: IEC 61162-1:2024 §8.3.34.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Etl {
    /// UTC time of the condition change.
    pub event_time_utc: Option<String>,
    /// Order (O) or answer-back (A).
    pub message_type: Option<char>,
    /// Engine telegraph position code.
    pub telegraph_position: Option<u8>,
    /// Sub-telegraph position code.
    pub sub_telegraph_position: Option<u8>,
    /// Location from which the telegraph is operated.
    pub operating_location: Option<char>,
    /// Engine or shaft number counted from the centreline.
    pub engine_number: Option<u8>,
}

impl Etl {
    /// Parse decoded frame fields. Missing or malformed fields become None where applicable.
    pub fn parse(fields: &[&str]) -> Self {
        let mut r = FieldReader::new(fields);
        Self {
            event_time_utc: r.string(),
            message_type: r.char(),
            telegraph_position: r.u8(),
            sub_telegraph_position: r.u8(),
            operating_location: r.char(),
            engine_number: r.u8(),
        }
    }
}

impl NmeaEncodable for Etl {
    const SENTENCE_TYPE: &str = "ETL";

    fn encode(&self) -> Result<Vec<String>, crate::EncodeError> {
        let mut w = FieldWriter::new();
        w.string(self.event_time_utc.as_deref());
        w.char(self.message_type);
        w.string(
            self.telegraph_position
                .map(|value| format!("{value:02}"))
                .as_deref(),
        );
        w.string(
            self.sub_telegraph_position
                .map(|value| format!("{value:02}"))
                .as_deref(),
        );
        w.char(self.operating_location);
        w.u8(self.engine_number);
        w.finish()
    }
}
