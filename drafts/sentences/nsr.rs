use crate::nmea::field::{FieldReader, FieldWriter, NmeaEncodable};

/// NSR - Navigation status report.
///
/// Wire layout: IEC 61162-1:2024 §8.3.74.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Nsr {
    /// Integrity of heading.
    pub heading_integrity: Option<char>,
    /// Plausibility of heading.
    pub heading_plausibility: Option<char>,
    /// Integrity of position.
    pub position_integrity: Option<char>,
    /// Plausibility of position.
    pub position_plausibility: Option<char>,
    /// Integrity of speed through water.
    pub stw_integrity: Option<char>,
    /// Plausibility of speed through water.
    pub stw_plausibility: Option<char>,
    /// Integrity of speed and course over ground.
    pub ground_integrity: Option<char>,
    /// Plausibility of speed and course over ground.
    pub ground_plausibility: Option<char>,
    /// Integrity of depth.
    pub depth_integrity: Option<char>,
    /// Plausibility of depth.
    pub depth_plausibility: Option<char>,
    /// Speed through water source mode.
    pub stw_mode: Option<char>,
    /// Integrity of time.
    pub time_integrity: Option<char>,
    /// Plausibility of time.
    pub time_plausibility: Option<char>,
}

impl Nsr {
    /// Parse decoded frame fields. Missing or malformed fields become None where applicable.
    pub fn parse(fields: &[&str]) -> Self {
        let mut r = FieldReader::new(fields);
        Self {
            heading_integrity: r.char(),
            heading_plausibility: r.char(),
            position_integrity: r.char(),
            position_plausibility: r.char(),
            stw_integrity: r.char(),
            stw_plausibility: r.char(),
            ground_integrity: r.char(),
            ground_plausibility: r.char(),
            depth_integrity: r.char(),
            depth_plausibility: r.char(),
            stw_mode: r.char(),
            time_integrity: r.char(),
            time_plausibility: r.char(),
        }
    }
}

impl NmeaEncodable for Nsr {
    const SENTENCE_TYPE: &str = "NSR";

    fn encode(&self) -> Result<Vec<String>, crate::EncodeError> {
        let mut w = FieldWriter::new();
        w.char(self.heading_integrity);
        w.char(self.heading_plausibility);
        w.char(self.position_integrity);
        w.char(self.position_plausibility);
        w.char(self.stw_integrity);
        w.char(self.stw_plausibility);
        w.char(self.ground_integrity);
        w.char(self.ground_plausibility);
        w.char(self.depth_integrity);
        w.char(self.depth_plausibility);
        w.char(self.stw_mode);
        w.char(self.time_integrity);
        w.char(self.time_plausibility);
        w.finish()
    }
}
