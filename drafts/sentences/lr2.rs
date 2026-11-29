use crate::nmea::field::{FieldReader, FieldWriter, NmeaEncodable};

/// LR2 - Second AIS long-range reply.
///
/// Wire layout: IEC 61162-1:2024 §8.3.60.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Lr2 {
    /// Interrogation sequence number.
    pub sequence: Option<u8>,
    /// MMSI of the responder.
    pub responder_mmsi: Option<String>,
    /// Position date in DDMMYYYY form.
    pub date: Option<String>,
    /// UTC time of the position.
    pub time_utc: Option<String>,
    /// Latitude magnitude in DDMM form.
    pub latitude: Option<f64>,
    /// Latitude hemisphere.
    pub north_south: Option<char>,
    /// Longitude magnitude in DDDMM form.
    pub longitude: Option<f64>,
    /// Longitude hemisphere.
    pub east_west: Option<char>,
    /// Course over ground in true degrees.
    pub course_true_deg: Option<f32>,
    /// True-course indicator, when transmitted.
    pub course_reference: Option<char>,
    /// Speed over ground in knots.
    pub speed_knots: Option<f32>,
    /// Knots indicator, when transmitted.
    pub speed_unit: Option<char>,
}

impl Lr2 {
    /// Parse decoded frame fields. Missing or malformed fields become None where applicable.
    pub fn parse(fields: &[&str]) -> Self {
        let mut r = FieldReader::new(fields);
        Self {
            sequence: r.u8(),
            responder_mmsi: r.string(),
            date: r.string(),
            time_utc: r.string(),
            latitude: r.f64(),
            north_south: r.char(),
            longitude: r.f64(),
            east_west: r.char(),
            course_true_deg: r.f32(),
            course_reference: r.char().filter(|value| matches!(value, 'T')),
            speed_knots: r.f32(),
            speed_unit: r.char().filter(|value| matches!(value, 'N')),
        }
    }
}

impl NmeaEncodable for Lr2 {
    const SENTENCE_TYPE: &str = "LR2";

    fn encode(&self) -> Result<Vec<String>, crate::EncodeError> {
        let mut w = FieldWriter::new();
        w.u8(self.sequence);
        w.string(self.responder_mmsi.as_deref());
        w.string(self.date.as_deref());
        w.string(self.time_utc.as_deref());
        w.lat(self.latitude);
        w.char(self.north_south);
        w.lon(self.longitude);
        w.char(self.east_west);
        w.f32(self.course_true_deg);
        w.char(self.course_reference);
        w.f32(self.speed_knots);
        w.char(self.speed_unit);
        w.finish()
    }
}
