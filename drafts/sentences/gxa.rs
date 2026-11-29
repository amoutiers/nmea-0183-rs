use crate::nmea::field::{FieldReader, FieldWriter, NmeaEncodable};

/// GXA - TRANSIT fix at a waypoint.
///
/// Wire layout: NMEA 0183 Sentences Not Recommended for New Designs (2008), p. 5.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Gxa {
    /// UTC time of the fix.
    pub time_utc: Option<String>,
    /// Latitude magnitude in DDMM form.
    pub latitude: Option<f64>,
    /// Latitude hemisphere.
    pub north_south: Option<char>,
    /// Longitude magnitude in DDDMM form.
    pub longitude: Option<f64>,
    /// Longitude hemisphere.
    pub east_west: Option<char>,
    /// Waypoint identifier.
    pub waypoint_id: Option<String>,
    /// TRANSIT satellite number.
    pub satellite_number: Option<u8>,
}

impl Gxa {
    /// Parse decoded frame fields. Missing or malformed fields become None where applicable.
    pub fn parse(fields: &[&str]) -> Self {
        let mut r = FieldReader::new(fields);
        Self {
            time_utc: r.string(),
            latitude: r.f64(),
            north_south: r.char(),
            longitude: r.f64(),
            east_west: r.char(),
            waypoint_id: r.string(),
            satellite_number: r.u8(),
        }
    }
}

impl NmeaEncodable for Gxa {
    const SENTENCE_TYPE: &str = "GXA";

    fn encode(&self) -> Result<Vec<String>, crate::EncodeError> {
        let mut w = FieldWriter::new();
        w.string(self.time_utc.as_deref());
        w.lat(self.latitude);
        w.char(self.north_south);
        w.lon(self.longitude);
        w.char(self.east_west);
        w.string(self.waypoint_id.as_deref());
        w.u8(self.satellite_number);
        w.finish()
    }
}
