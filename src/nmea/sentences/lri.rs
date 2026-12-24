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

impl Lri {
    fn write_fields(&self, w: &mut FieldWriter<'_>) {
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
    }
}

impl NmeaEncodable for Lri {
    const SENTENCE_TYPE: &str = "LRI";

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

    // Synthetic fixture based on IEC 61162-1:2024 §8.3.63.
    const FIXTURE: &str = "$AILRI,6,0,003123456,,5620.5,N,00410.5,E,5410.5,N,00110.5,W*7B";

    fn expected() -> Lri {
        Lri {
            sequence: Some(6),
            control_flag: Some('0'),
            requestor_mmsi: Some("003123456".into()),
            destination_mmsi: None,
            northeast_latitude: Some(5620.5),
            northeast_north_south: Some('N'),
            northeast_longitude: Some(410.5),
            northeast_east_west: Some('E'),
            southwest_latitude: Some(5410.5),
            southwest_north_south: Some('N'),
            southwest_longitude: Some(110.5),
            southwest_east_west: Some('W'),
        }
    }

    #[test]
    fn lri_addressed_station_synthetic() {
        // Synthetic fixture based on IEC 61162-1:2024 §8.3.63.
        let fixture = "$AILRI,6,0,003123456,000111222,,,,,,,,*5E";
        let frame = parse_frame(fixture).expect("fixture checksum");
        let expected = Lri {
            sequence: Some(6),
            control_flag: Some('0'),
            requestor_mmsi: Some("003123456".into()),
            destination_mmsi: Some("000111222".into()),
            northeast_latitude: None,
            northeast_north_south: None,
            northeast_longitude: None,
            northeast_east_west: None,
            southwest_latitude: None,
            southwest_north_south: None,
            southwest_longitude: None,
            southwest_east_west: None,
        };
        assert_eq!(Lri::parse(&frame.fields), expected);
        let encoded = expected.to_sentence("AI").expect("encode");
        assert_eq!(encoded.trim_end(), fixture);
    }

    #[test]
    fn lri_control_flag() {
        assert_eq!(Lri::parse(&["6", "1"]).control_flag, Some('1'));
        assert_eq!(Lri::parse(&["6", "2"]).control_flag, None);
    }

    #[test]
    fn lri_empty() {
        assert_eq!(Lri::parse(&[]), Lri::default());
        assert_eq!(Lri::parse(&[""; 12]), Lri::default());
        let encoded = Lri::default()
            .to_sentence("AI")
            .expect("encode empty fields");
        let frame = parse_frame(&encoded).expect("parse empty frame");
        assert_eq!(Lri::parse(&frame.fields), Lri::default());
    }

    #[test]
    fn lri_encode_roundtrip() {
        let original = expected();
        let encoded = original.to_sentence("AI").expect("encode");
        assert_eq!(encoded.trim_end(), FIXTURE);
        let frame = parse_frame(&encoded).expect("parse encoded frame");
        assert_eq!(Lri::parse(&frame.fields), original);
    }

    #[test]
    fn lri_values_synthetic() {
        let frame = parse_frame(FIXTURE).expect("fixture checksum");
        assert_eq!(frame.sentence_type, "LRI");
        assert_eq!(Lri::parse(&frame.fields), expected());
        assert_eq!(expected().encode().expect("encode fields"), frame.fields);
    }
}
