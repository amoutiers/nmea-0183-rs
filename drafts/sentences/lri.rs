use crate::nmea::field::{FieldReader, FieldWriter, NmeaEncodable};

/// LRI - AIS long-range interrogation.
///
/// Wire layout: IEC 61162-1:2024 §8.3.63.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Lri {
    /// Sequence number shared with the following LRF.
    pub sequence: Option<u8>,
    /// Reply logic selector, 0 or 1.
    pub control_flag: Option<char>,
    /// MMSI of the requestor.
    pub requestor_mmsi: Option<String>,
    /// MMSI of the destination, empty for a geographic query.
    pub destination_mmsi: Option<String>,
    /// Northeast latitude magnitude in DDMM form.
    pub northeast_latitude: Option<f64>,
    /// Northeast latitude hemisphere.
    pub northeast_north_south: Option<char>,
    /// Northeast longitude magnitude in DDDMM form.
    pub northeast_longitude: Option<f64>,
    /// Northeast longitude hemisphere.
    pub northeast_east_west: Option<char>,
    /// Southwest latitude magnitude in DDMM form.
    pub southwest_latitude: Option<f64>,
    /// Southwest latitude hemisphere.
    pub southwest_north_south: Option<char>,
    /// Southwest longitude magnitude in DDDMM form.
    pub southwest_longitude: Option<f64>,
    /// Southwest longitude hemisphere.
    pub southwest_east_west: Option<char>,
}

impl Lri {
    /// Parse decoded frame fields. Missing or malformed fields become None where applicable.
    pub fn parse(fields: &[&str]) -> Self {
        let mut r = FieldReader::new(fields);
        Self {
            sequence: r.u8(),
            control_flag: r.char().filter(|value| matches!(value, '0' | '1')),
            requestor_mmsi: r.string(),
            destination_mmsi: r.string(),
            northeast_latitude: r.f64(),
            northeast_north_south: r.char(),
            northeast_longitude: r.f64(),
            northeast_east_west: r.char(),
            southwest_latitude: r.f64(),
            southwest_north_south: r.char(),
            southwest_longitude: r.f64(),
            southwest_east_west: r.char(),
        }
    }
}

impl NmeaEncodable for Lri {
    const SENTENCE_TYPE: &str = "LRI";

    fn encode(&self) -> Result<Vec<String>, crate::EncodeError> {
        let mut w = FieldWriter::new();
        w.u8(self.sequence);
        w.char(self.control_flag);
        w.string(self.requestor_mmsi.as_deref());
        w.string(self.destination_mmsi.as_deref());
        w.lat(self.northeast_latitude);
        w.char(self.northeast_north_south);
        w.lon(self.northeast_longitude);
        w.char(self.northeast_east_west);
        w.lat(self.southwest_latitude);
        w.char(self.southwest_north_south);
        w.lon(self.southwest_longitude);
        w.char(self.southwest_east_west);
        w.finish()
    }
}
