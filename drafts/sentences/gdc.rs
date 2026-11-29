use crate::nmea::field::{FieldReader, FieldWriter, NmeaEncodable};

/// GDC - GNSS differential correction for one satellite.
///
/// Wire layout: IEC 61162-1:2024 §8.3.39.
/// The enclosing frame carries the constellation talker ID.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Gdc {
    /// Sentence count in this response.
    pub total_sentences: Option<u8>,
    /// Index in this response.
    pub sentence_number: Option<u8>,
    /// Satellites with corrections across all constellations.
    pub total_satellites: Option<u32>,
    /// Satellite identifier in the constellation named by the talker.
    pub satellite_id: Option<u16>,
    /// Correction in metres.
    pub pseudorange_correction_m: Option<f32>,
    /// Constellation-specific issue of correction data.
    pub issue_of_data: Option<u32>,
    /// Time of week, or GLONASS time of day, in seconds.
    pub epoch_time_s: Option<u32>,
    /// Modified Z-count in seconds.
    pub modified_z_count_s: Option<f32>,
    /// User differential range error in metres.
    pub udre_m: Option<f32>,
    /// Hexadecimal signal or channel identifier.
    pub signal_id: Option<char>,
}

impl Gdc {
    /// Parse decoded frame fields. Missing or malformed fields become None where applicable.
    pub fn parse(fields: &[&str]) -> Self {
        let mut r = FieldReader::new(fields);
        Self {
            total_sentences: r.u8(),
            sentence_number: r.u8(),
            total_satellites: r.u32(),
            satellite_id: r.u16(),
            pseudorange_correction_m: r.f32(),
            issue_of_data: r.u32(),
            epoch_time_s: r.u32(),
            modified_z_count_s: r.f32(),
            udre_m: r.f32(),
            signal_id: r.char(),
        }
    }
}

impl NmeaEncodable for Gdc {
    const SENTENCE_TYPE: &str = "GDC";

    fn encode(&self) -> Result<Vec<String>, crate::EncodeError> {
        let mut w = FieldWriter::new();
        w.u8(self.total_sentences);
        w.u8(self.sentence_number);
        w.u32(self.total_satellites);
        w.u16(self.satellite_id);
        w.f32(self.pseudorange_correction_m);
        w.u32(self.issue_of_data);
        w.u32(self.epoch_time_s);
        w.f32(self.modified_z_count_s);
        w.f32(self.udre_m);
        w.char(self.signal_id);
        w.finish()
    }
}
