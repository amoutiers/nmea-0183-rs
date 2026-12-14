use crate::nmea::field::{FieldReader, FieldWriter, NmeaEncodable};

/// SSD - AIS ship static data.
///
/// Wire: `call_sign,ship_name,dimension_a,dimension_b,dimension_c,dimension_d,dte_indicator,source`
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Ssd {
    /// Ship's call sign. `None` is a null field, meaning the previous value is unchanged;
    /// `Some("@@@@@@@")` means the call sign is unavailable.
    pub call_sign: Option<String>,
    /// Ship's name. `None` is a null field, meaning the previous value is unchanged;
    /// `Some("@@@@@@@@@@@@@@@@@@@@")` means the name is unavailable.
    pub ship_name: Option<String>,
    /// Distance in metres from the bow to the position reference point (0 to 511).
    pub dimension_a: Option<u16>,
    /// Distance in metres from the stern to the position reference point (0 to 511).
    pub dimension_b: Option<u16>,
    /// Distance in metres from the port beam to the position reference point (0 to 63).
    pub dimension_c: Option<u8>,
    /// Distance in metres from the starboard beam to the position reference point (0 to 63).
    pub dimension_d: Option<u8>,
    /// Data terminal equipment indicator: `0` supports communication, `1` is unknown or unavailable.
    pub dte_indicator: Option<u8>,
    /// Talker ID of the equipment at this location.
    pub source: Option<String>,
}

impl Ssd {
    /// Parse fields from a decoded NMEA frame.
    /// Missing or malformed fields become `None` in the returned value.
    pub fn parse(fields: &[&str]) -> Self {
        let mut r = FieldReader::new(fields);
        Self {
            call_sign: r.string(),
            ship_name: r.string(),
            dimension_a: r.u16(),
            dimension_b: r.u16(),
            dimension_c: r.u8(),
            dimension_d: r.u8(),
            dte_indicator: r.u8(),
            source: r.string(),
        }
    }
}

impl Ssd {
    fn write_fields(&self, w: &mut FieldWriter<'_>) {
        w.string(self.call_sign.as_deref());
        w.string(self.ship_name.as_deref());
        w.u16(self.dimension_a);
        w.u16(self.dimension_b);
        w.u8(self.dimension_c);
        w.u8(self.dimension_d);
        w.u8(self.dte_indicator);
        w.string(self.source.as_deref());
    }
}

impl NmeaEncodable for Ssd {
    const SENTENCE_TYPE: &str = "SSD";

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
    fn ssd_empty() {
        assert_eq!(Ssd::parse(&[""; 8]), Ssd::default());
        assert_eq!(Ssd::parse(&[]), Ssd::default());
    }

    #[test]
    fn ssd_encode_roundtrip() {
        let original = Ssd {
            call_sign: Some("TUVSUD".into()),
            ship_name: Some("TUV SUD A".into()),
            dimension_a: Some(511),
            dimension_b: Some(255),
            dimension_c: Some(63),
            dimension_d: Some(4),
            dte_indicator: Some(0),
            source: Some("GP".into()),
        };
        let sentence = original.to_sentence("AI").expect("encode SSD");
        let frame = parse_frame(&sentence).expect("re-parse SSD");
        assert_eq!(Ssd::parse(&frame.fields), original);
    }

    #[test]
    fn ssd_values_ocean_signal_atb1() {
        // Ocean Signal ATB1 test report 75936859-01, ship static data test.
        // https://fccid.io/XYEATB1/Test-Report/Document-75936859-01-Issue-03-ATB1-4357980
        let frame = parse_frame("$AISSD,1234567,TUV TEST B,1,2,3,4,1,AI*42").expect("valid SSD frame");
        let ssd = Ssd::parse(&frame.fields);
        assert_eq!(ssd.call_sign.as_deref(), Some("1234567"));
        assert_eq!(ssd.ship_name.as_deref(), Some("TUV TEST B"));
        assert_eq!(ssd.dimension_a, Some(1));
        assert_eq!(ssd.dimension_b, Some(2));
        assert_eq!(ssd.dimension_c, Some(3));
        assert_eq!(ssd.dimension_d, Some(4));
        assert_eq!(ssd.dte_indicator, Some(1));
        assert_eq!(ssd.source.as_deref(), Some("AI"));
    }
}
