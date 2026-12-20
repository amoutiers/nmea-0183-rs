use crate::nmea::field::{FieldReader, FieldWriter, NmeaEncodable};

/// GLC - Loran-C Position.
///
/// Wire layout: NMEA 0183 version 3.01, GLC. Secondary stations are listed
/// by coding delay. An unavailable station has empty fields in its slot.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Glc {
    /// Loran-C chain group repetition interval in tens of microseconds.
    pub gri: Option<u16>,
    /// Master-station time of arrival in microseconds.
    pub master_toa: Option<f64>,
    /// Master-station signal status.
    pub master_status: Option<char>,
    /// First secondary-station time difference in microseconds.
    pub td1: Option<f64>,
    /// First secondary-station signal status.
    pub td1_status: Option<char>,
    /// Second secondary-station time difference in microseconds.
    pub td2: Option<f64>,
    /// Second secondary-station signal status.
    pub td2_status: Option<char>,
    /// Third secondary-station time difference in microseconds.
    pub td3: Option<f64>,
    /// Third secondary-station signal status.
    pub td3_status: Option<char>,
    /// Fourth secondary-station time difference in microseconds.
    pub td4: Option<f64>,
    /// Fourth secondary-station signal status.
    pub td4_status: Option<char>,
    /// Fifth secondary-station time difference in microseconds.
    pub td5: Option<f64>,
    /// Fifth secondary-station signal status.
    pub td5_status: Option<char>,
}

impl Glc {
    /// Parse fields from a decoded NMEA frame.
    /// Missing or malformed fields become `None`.
    pub fn parse(fields: &[&str]) -> Self {
        let mut r = FieldReader::new(fields);
        Self {
            gri: r.u16(),
            master_toa: r.f64(),
            master_status: r.char(),
            td1: r.f64(),
            td1_status: r.char(),
            td2: r.f64(),
            td2_status: r.char(),
            td3: r.f64(),
            td3_status: r.char(),
            td4: r.f64(),
            td4_status: r.char(),
            td5: r.f64(),
            td5_status: r.char(),
        }
    }
}

impl Glc {
    fn write_fields(&self, w: &mut FieldWriter<'_>) {
        w.u16_padded(self.gri, 4);
        w.f64(self.master_toa);
        w.char(self.master_status);
        w.f64(self.td1);
        w.char(self.td1_status);
        w.f64(self.td2);
        w.char(self.td2_status);
        w.f64(self.td3);
        w.char(self.td3_status);
        w.f64(self.td4);
        w.char(self.td4_status);
        w.f64(self.td5);
        w.char(self.td5_status);
    }
}

impl NmeaEncodable for Glc {
    const SENTENCE_TYPE: &str = "GLC";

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
    fn glc_empty() {
        assert_eq!(Glc::parse(&[]), Glc::default());
    }

    #[test]
    fn glc_encode_roundtrip() {
        let original = Glc {
            gri: Some(123),
            master_toa: Some(0.0),
            master_status: Some('A'),
            td5: Some(72_894.273_8),
            td5_status: Some('A'),
            ..Glc::default()
        };
        let fields = original.encode().expect("encode fields");
        assert_eq!(fields[0], "0123");
        assert_eq!(fields[11], "72894.2738");
        let encoded = original.to_sentence("LC").expect("encode GLC");
        let frame = parse_frame(&encoded).expect("decode GLC");
        assert_eq!(Glc::parse(&frame.fields), original);
    }

    #[test]
    fn glc_rejects_nonfinite_timing() {
        let value = Glc { td1: Some(f64::INFINITY), ..Glc::default() };
        assert!(matches!(value.encode(), Err(crate::EncodeError::NonFiniteNumber)));
        let mut wire = String::new();
        assert!(matches!(value.to_sentence_into("LC", &mut wire), Err(crate::EncodeError::NonFiniteNumber)));
    }

    #[test]
    fn glc_values_ion() {
        // Fixture published in James Carroll, "Performance Analysis of an Integrated
        // GPS/Loran-C Tracking System", ION AM 2005, Fig. 3, p. 4:
        // https://www.loran.org/proceedings/Meeting2005/Session%207%20-%20eLoran%20Applications/Carroll_ILA34.pdf
        const FIXTURE: &str =
            "$LCGLC,9610,0.0,A,,,29658.0232,A,41180.0079,A,58421.9709,A,72894.2738,A*08";

        let body = FIXTURE
            .strip_prefix('$')
            .and_then(|sentence| sentence.split_once('*').map(|(body, _)| body))
            .expect("NMEA fixture has body and checksum");
        let checksum = body.bytes().fold(0u8, |checksum, byte| checksum ^ byte);
        assert_eq!(checksum, 0x08);

        let frame = parse_frame(FIXTURE).expect("valid ION GLC frame");
        let glc = Glc::parse(&frame.fields);

        assert_eq!(glc.gri, Some(9610));
        assert!((glc.master_toa.expect("master TOA") - 0.0).abs() < 0.000_1);
        assert_eq!(glc.master_status, Some('A'));
        assert_eq!(glc.td1, None);
        assert_eq!(glc.td1_status, None);
        assert!((glc.td2.expect("TD2") - 29_658.023_2).abs() < 1e-8);
        assert_eq!(glc.td2_status, Some('A'));
        assert!((glc.td3.expect("TD3") - 41_180.007_9).abs() < 1e-8);
        assert_eq!(glc.td3_status, Some('A'));
        assert!((glc.td4.expect("TD4") - 58_421.970_9).abs() < 1e-8);
        assert_eq!(glc.td4_status, Some('A'));
        assert!((glc.td5.expect("TD5") - 72_894.273_8).abs() < 1e-8);
        assert_eq!(glc.td5_status, Some('A'));

        let sentence = glc.to_sentence("LC").expect("encode GLC");
        let frame = parse_frame(sentence.trim()).expect("re-parse GLC");
        assert_eq!(Glc::parse(&frame.fields), glc);
    }
}
