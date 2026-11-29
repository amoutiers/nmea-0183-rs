use crate::nmea::field::{FieldReader, FieldWriter, NmeaEncodable};

/// TRF - TRANSIT fix data.
///
/// Wire layout: NMEA 0183 Sentences Not Recommended for New Designs (2008), p. 14.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Trf {
    /// UTC time of the fix.
    pub time_utc: Option<String>,
    /// Position date in DDMMYY form.
    pub date: Option<String>,
    /// Latitude magnitude in DDMM form.
    pub latitude: Option<f64>,
    /// Latitude hemisphere.
    pub north_south: Option<char>,
    /// Longitude magnitude in DDDMM form.
    pub longitude: Option<f64>,
    /// Longitude hemisphere.
    pub east_west: Option<char>,
    /// Satellite elevation angle in degrees.
    pub elevation_deg: Option<f32>,
    /// Number of iterations.
    pub iterations: Option<u32>,
    /// Number of Doppler intervals.
    pub doppler_intervals: Option<u32>,
    /// Update distance in nautical miles.
    pub update_distance_nm: Option<f32>,
    /// TRANSIT satellite identifier.
    pub satellite_id: Option<u16>,
    /// Fix validity, A or V.
    pub status: Option<char>,
}

impl Trf {
    /// Parse decoded frame fields. Missing or malformed fields become None where applicable.
    pub fn parse(fields: &[&str]) -> Self {
        let mut r = FieldReader::new(fields);
        Self {
            time_utc: r.string(),
            date: r.string(),
            latitude: r.f64(),
            north_south: r.char(),
            longitude: r.f64(),
            east_west: r.char(),
            elevation_deg: r.f32(),
            iterations: r.u32(),
            doppler_intervals: r.u32(),
            update_distance_nm: r.f32(),
            satellite_id: r.u16(),
            status: r.char(),
        }
    }
}

impl NmeaEncodable for Trf {
    const SENTENCE_TYPE: &str = "TRF";

    fn encode(&self) -> Result<Vec<String>, crate::EncodeError> {
        let mut w = FieldWriter::new();
        w.string(self.time_utc.as_deref());
        w.string(self.date.as_deref());
        w.lat(self.latitude);
        w.char(self.north_south);
        w.lon(self.longitude);
        w.char(self.east_west);
        w.f32(self.elevation_deg);
        w.u32(self.iterations);
        w.u32(self.doppler_intervals);
        w.f32(self.update_distance_nm);
        w.string(
            self.satellite_id
                .map(|value| format!("{value:03}"))
                .as_deref(),
        );
        w.char(self.status);
        w.finish()
    }
}
