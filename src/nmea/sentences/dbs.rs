use crate::nmea::field::{FieldReader, FieldWriter, NmeaEncodable};

/// DBS — Depth Below Surface.
///
/// Wire: `depth_f,f,depth_m,M,depth_F,F`
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Dbs {
    /// Depth below surface in feet.
    pub depth_feet: Option<f32>,
    /// Depth below surface in meters.
    pub depth_meters: Option<f32>,
    /// Depth below surface in fathoms.
    pub depth_fathoms: Option<f32>,
}

impl Dbs {
    /// Parse fields from a decoded NMEA frame.
    /// Missing or malformed fields become `None` in the returned value.
    pub fn parse(fields: &[&str]) -> Self {
        let mut r = FieldReader::new(fields);
        let depth_feet = r.f32();
        r.skip();
        let depth_meters = r.f32();
        r.skip();
        let depth_fathoms = r.f32();
        Self {
            depth_feet,
            depth_meters,
            depth_fathoms,
        }
    }
}

impl Dbs {
    fn write_fields(&self, w: &mut FieldWriter<'_>) {
        w.f32(self.depth_feet);
        w.fixed('f');
        w.f32(self.depth_meters);
        w.fixed('M');
        w.f32(self.depth_fathoms);
        w.fixed('F');
    }
}

impl NmeaEncodable for Dbs {
    const SENTENCE_TYPE: &str = "DBS";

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

    #[test]
    fn dbs_empty() {
        let f = parse_frame("$IIDBS,,,,,,*55").expect("empty DBS frame");
        let d = Dbs::parse(&f.fields);
        assert!(d.depth_feet.is_none());
        assert!(d.depth_meters.is_none());
        assert!(d.depth_fathoms.is_none());
    }

    #[test]
    fn dbs_encode_roundtrip() {
        let original = Dbs {
            depth_feet: Some(35.53),
            depth_meters: Some(10.83),
            depth_fathoms: Some(5.85),
        };
        let sentence = original.to_sentence("II").expect("encode");
        assert!(sentence.starts_with("$IIDBS,"));

        let frame = parse_frame(sentence.trim()).expect("re-parse DBS sentence");
        let parsed = Dbs::parse(&frame.fields);

        assert_eq!(original, parsed);
    }

    #[test]
    fn dbs_signalk() {
        let f = parse_frame("$IIDBS,035.53,f,010.83,M,005.85,F*24").expect("valid DBS frame");
        let d = Dbs::parse(&f.fields);
        assert!((d.depth_meters.expect("depth_meters present") - 10.83).abs() < 0.01);
    }
}
