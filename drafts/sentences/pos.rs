use crate::nmea::field::{FieldReader, FieldWriter, NmeaEncodable};

/// POS - Device position and ship dimensions.
///
/// Wire layout: IEC 61162-1:2024 §8.3.76.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Pos {
    /// Talker ID of the equipment whose position is reported.
    pub equipment_type: Option<String>,
    /// Equipment number, 00 identifies the common reference point.
    pub equipment_number: Option<u8>,
    /// Position validity, A or V.
    pub position_status: Option<char>,
    /// Offset from the centreline in metres, positive to starboard.
    pub x_m: Option<f32>,
    /// Distance forward of the stern in metres.
    pub y_m: Option<f32>,
    /// Height above the summer load line in metres.
    pub z_m: Option<f32>,
    /// Dimensions validity, A or V.
    pub dimensions_status: Option<char>,
    /// Ship width in metres.
    pub width_m: Option<f32>,
    /// Ship overall length in metres.
    pub length_m: Option<f32>,
    /// Configuration command (C) or status report (R).
    pub status: Option<char>,
}

impl Pos {
    /// Parse decoded frame fields. Missing or malformed fields become None where applicable.
    pub fn parse(fields: &[&str]) -> Self {
        let mut r = FieldReader::new(fields);
        Self {
            equipment_type: r.string(),
            equipment_number: r.u8(),
            position_status: r.char(),
            x_m: r.f32(),
            y_m: r.f32(),
            z_m: r.f32(),
            dimensions_status: r.char(),
            width_m: r.f32(),
            length_m: r.f32(),
            status: r.char(),
        }
    }
}

impl NmeaEncodable for Pos {
    const SENTENCE_TYPE: &str = "POS";

    fn encode(&self) -> Result<Vec<String>, crate::EncodeError> {
        let mut w = FieldWriter::new();
        w.string(self.equipment_type.as_deref());
        w.string(
            self.equipment_number
                .map(|value| format!("{value:02}"))
                .as_deref(),
        );
        w.char(self.position_status);
        w.f32(self.x_m);
        w.f32(self.y_m);
        w.f32(self.z_m);
        w.char(self.dimensions_status);
        w.f32(self.width_m);
        w.f32(self.length_m);
        w.char(self.status);
        w.finish()
    }
}
