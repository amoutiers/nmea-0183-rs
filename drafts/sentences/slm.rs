use crate::nmea::field::{FieldReader, FieldWriter, NmeaEncodable};

/// SLM - Steering location and mode.
///
/// Wire layout: IEC 61162-1:2024 §8.3.91.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Slm {
    /// Passive (0), in control (1), or internal failure (2).
    pub system_status: Option<u8>,
    /// Code for the station controlling the steering system.
    pub location: Option<char>,
    /// Free text identifying the station when location is O.
    pub location_description: Option<String>,
    /// Steering mode code.
    pub mode: Option<char>,
    /// Equipment-supplied detail on the operating mode.
    pub submode: Option<String>,
}

impl Slm {
    /// Parse decoded frame fields. Missing or malformed fields become None where applicable.
    pub fn parse(fields: &[&str]) -> Self {
        let mut r = FieldReader::new(fields);
        Self {
            system_status: r.u8(),
            location: r.char(),
            location_description: r.string(),
            mode: r.char(),
            submode: r.string(),
        }
    }
}

impl NmeaEncodable for Slm {
    const SENTENCE_TYPE: &str = "SLM";

    fn encode(&self) -> Result<Vec<String>, crate::EncodeError> {
        let mut w = FieldWriter::new();
        w.u8(self.system_status);
        w.char(self.location);
        w.string(self.location_description.as_deref());
        w.char(self.mode);
        w.string(self.submode.as_deref());
        w.finish()
    }
}
