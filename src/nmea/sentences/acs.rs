use crate::nmea::field::{FieldReader, FieldWriter, NmeaEncodable};

/// ACS - AIS channel management information source.
///
/// Wire: `sequence,mmsi,time,day,month,year`
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Acs {
    /// Sequence number binding this sentence to the preceding ACA sentence.
    pub sequence: Option<u8>,
    /// MMSI of the information originator, retained as text to preserve leading zeroes.
    pub mmsi: Option<String>,
    /// UTC receipt time, retained as text to preserve its wire representation.
    pub time: Option<String>,
    /// UTC day, retained as text to preserve leading zeroes.
    pub day: Option<String>,
    /// UTC month, retained as text to preserve leading zeroes.
    pub month: Option<String>,
    /// UTC year.
    pub year: Option<String>,
}

impl Acs {
    /// Parse fields from a decoded NMEA frame.
    /// Missing or malformed fields become `None` in the returned value.
    pub fn parse(fields: &[&str]) -> Self {
        let mut r = FieldReader::new(fields);
        Self {
            sequence: r.u8(),
            mmsi: r.string(),
            time: r.string(),
            day: r.string(),
            month: r.string(),
            year: r.string(),
        }
    }
}

impl Acs {
    fn write_fields(&self, w: &mut FieldWriter<'_>) {
        w.u8(self.sequence);
        w.string(self.mmsi.as_deref());
        w.string(self.time.as_deref());
        w.string(self.day.as_deref());
        w.string(self.month.as_deref());
        w.string(self.year.as_deref());
    }
}

impl NmeaEncodable for Acs {
    const SENTENCE_TYPE: &str = "ACS";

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
    fn acs_empty() {
        assert_eq!(Acs::parse(&[""; 6]), Acs::default());
        assert_eq!(Acs::parse(&[]), Acs::default());
    }

    #[test]
    fn acs_encode_roundtrip() {
        let original = Acs {
            sequence: Some(2),
            mmsi: Some("012345678".into()),
            time: Some("012345.00".into()),
            day: Some("09".into()),
            month: Some("07".into()),
            year: Some("2019".into()),
        };
        let sentence = original.to_sentence("AI").expect("encode ACS");
        let frame = parse_frame(&sentence).expect("re-parse ACS");
        assert_eq!(Acs::parse(&frame.fields), original);
    }

    #[test]
    fn acs_values_ocean_signal_atb1() {
        // Ocean Signal ATB1 test report 75936859-01, channel management test.
        // https://fccid.io/XYEATB1/Test-Report/Document-75936859-01-Issue-03-ATB1-4357980
        let frame = parse_frame("$AIACS,3,4661000,142720.00,01,04,2019*7C").expect("valid ACS frame");
        let acs = Acs::parse(&frame.fields);
        assert_eq!(acs.sequence, Some(3));
        assert_eq!(acs.mmsi.as_deref(), Some("4661000"));
        assert_eq!(acs.time.as_deref(), Some("142720.00"));
        assert_eq!(acs.day.as_deref(), Some("01"));
        assert_eq!(acs.month.as_deref(), Some("04"));
        assert_eq!(acs.year.as_deref(), Some("2019"));
    }
}
