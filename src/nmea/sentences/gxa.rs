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

impl Gxa {
    fn write_fields(&self, w: &mut FieldWriter<'_>) {
        w.string(self.time_utc.as_deref());
        w.lat(self.latitude);
        w.char(self.north_south);
        w.lon(self.longitude);
        w.char(self.east_west);
        w.string(self.waypoint_id.as_deref());
        w.u8(self.satellite_number);
    }
}

impl NmeaEncodable for Gxa {
    const SENTENCE_TYPE: &str = "GXA";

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

    // Synthetic fixture based on NMEA 0183 Sentences Not Recommended for New Designs (2008), p. 5.
    const FIXTURE: &str = "$TRGXA,120102.25,0545.25,S,07945.5,W,BUOY1,6*56";

    fn expected() -> Gxa {
        Gxa {
            time_utc: Some("120102.25".into()),
            latitude: Some(545.25),
            north_south: Some('S'),
            longitude: Some(7945.5),
            east_west: Some('W'),
            waypoint_id: Some("BUOY1".into()),
            satellite_number: Some(6),
        }
    }

    #[test]
    fn gxa_empty() {
        assert_eq!(Gxa::parse(&[]), Gxa::default());
        let encoded = Gxa::default()
            .to_sentence("TR")
            .expect("encode empty fields");
        let frame = parse_frame(&encoded).expect("parse empty frame");
        assert_eq!(Gxa::parse(&frame.fields), Gxa::default());
    }

    #[test]
    fn gxa_encode_roundtrip() {
        let original = expected();
        let encoded = original.to_sentence("TR").expect("encode");
        assert_eq!(encoded.trim_end(), FIXTURE);
        let frame = parse_frame(&encoded).expect("parse encoded frame");
        assert_eq!(Gxa::parse(&frame.fields), original);
    }

    #[test]
    fn gxa_values_synthetic() {
        let frame = parse_frame(FIXTURE).expect("fixture checksum");
        assert_eq!(frame.sentence_type, "GXA");
        assert_eq!(Gxa::parse(&frame.fields), expected());
        assert_eq!(expected().encode().expect("encode fields"), frame.fields);
    }
}
