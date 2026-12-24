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

impl Lr2 {
    fn write_fields(&self, w: &mut FieldWriter<'_>) {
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
    }
}

impl NmeaEncodable for Lr2 {
    const SENTENCE_TYPE: &str = "LR2";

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

    // Synthetic fixture based on IEC 61162-1:2024 §8.3.60.
    const FIXTURE: &str = "$AILR2,6,003123456,02032024,120102.25,0545.25,S,07945.5,W,123.5,T,8.25,N*27";

    fn expected() -> Lr2 {
        Lr2 {
            sequence: Some(6),
            responder_mmsi: Some("003123456".into()),
            date: Some("02032024".into()),
            time_utc: Some("120102.25".into()),
            latitude: Some(545.25),
            north_south: Some('S'),
            longitude: Some(7945.5),
            east_west: Some('W'),
            course_true_deg: Some(123.5),
            course_reference: Some('T'),
            speed_knots: Some(8.25),
            speed_unit: Some('N'),
        }
    }

    #[test]
    fn lr2_empty() {
        assert_eq!(Lr2::parse(&[]), Lr2::default());
        assert_eq!(Lr2::parse(&[""; 12]), Lr2::default());
        let encoded = Lr2::default()
            .to_sentence("AI")
            .expect("encode empty fields");
        let frame = parse_frame(&encoded).expect("parse empty frame");
        assert_eq!(Lr2::parse(&frame.fields), Lr2::default());
    }

    #[test]
    fn lr2_encode_roundtrip() {
        let original = expected();
        let encoded = original.to_sentence("AI").expect("encode");
        assert_eq!(encoded.trim_end(), FIXTURE);
        let frame = parse_frame(&encoded).expect("parse encoded frame");
        assert_eq!(Lr2::parse(&frame.fields), original);
    }

    #[test]
    fn lr2_invalid_indicators() {
        let report = Lr2::parse(&["", "", "", "", "", "", "", "", "12.5", "M", "2.5", "K"]);
        assert_eq!(report.course_reference, None);
        assert_eq!(report.speed_unit, None);
    }

    #[test]
    fn lr2_position_unavailable_synthetic() {
        // Synthetic fixture based on IEC 61162-1:2024 §8.3.60.
        let fixture = "$AILR2,6,003123456,02032024,,,,,,,T,,N*39";
        let frame = parse_frame(fixture).expect("fixture checksum");
        let expected = Lr2 {
            sequence: Some(6),
            responder_mmsi: Some("003123456".into()),
            date: Some("02032024".into()),
            time_utc: None,
            latitude: None,
            north_south: None,
            longitude: None,
            east_west: None,
            course_true_deg: None,
            course_reference: Some('T'),
            speed_knots: None,
            speed_unit: Some('N'),
        };
        assert_eq!(Lr2::parse(&frame.fields), expected);
        let encoded = expected.to_sentence("AI").expect("encode");
        assert_eq!(encoded.trim_end(), fixture);
    }

    #[test]
    fn lr2_values_synthetic() {
        let frame = parse_frame(FIXTURE).expect("fixture checksum");
        assert_eq!(frame.sentence_type, "LR2");
        assert_eq!(Lr2::parse(&frame.fields), expected());
        assert_eq!(expected().encode().expect("encode fields"), frame.fields);
    }
}
