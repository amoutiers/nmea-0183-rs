use crate::nmea::field::{FieldReader, FieldWriter, NmeaEncodable};

/// LCD - Loran-C signal data.
///
/// NMEA 0183 v3.01, p. 53. Secondary stations are in coding-delay order.
///
/// Wire: `gri,master_snr,master_ecd,s1_snr,s1_ecd,...,s5_snr,s5_ecd`
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Lcd {
    /// Loran-C chain group repetition interval, in tens of microseconds.
    pub gri: Option<u16>,
    /// Master-station relative signal-to-noise ratio.
    pub master_snr: Option<u16>,
    /// Master-station relative envelope-to-cycle difference.
    pub master_ecd: Option<i16>,
    /// First secondary-station relative signal-to-noise ratio.
    pub secondary_1_snr: Option<u16>,
    /// First secondary-station relative envelope-to-cycle difference.
    pub secondary_1_ecd: Option<i16>,
    /// Second secondary-station relative signal-to-noise ratio.
    pub secondary_2_snr: Option<u16>,
    /// Second secondary-station relative envelope-to-cycle difference.
    pub secondary_2_ecd: Option<i16>,
    /// Third secondary-station relative signal-to-noise ratio.
    pub secondary_3_snr: Option<u16>,
    /// Third secondary-station relative envelope-to-cycle difference.
    pub secondary_3_ecd: Option<i16>,
    /// Fourth secondary-station relative signal-to-noise ratio.
    pub secondary_4_snr: Option<u16>,
    /// Fourth secondary-station relative envelope-to-cycle difference.
    pub secondary_4_ecd: Option<i16>,
    /// Fifth secondary-station relative signal-to-noise ratio.
    pub secondary_5_snr: Option<u16>,
    /// Fifth secondary-station relative envelope-to-cycle difference.
    pub secondary_5_ecd: Option<i16>,
}

impl Lcd {
    /// Parse fields from a decoded NMEA frame.
    /// Missing or malformed fields become `None`.
    pub fn parse(fields: &[&str]) -> Self {
        let mut r = FieldReader::new(fields);
        Self {
            gri: r.u16(),
            master_snr: r.u16(),
            master_ecd: r.i16(),
            secondary_1_snr: r.u16(),
            secondary_1_ecd: r.i16(),
            secondary_2_snr: r.u16(),
            secondary_2_ecd: r.i16(),
            secondary_3_snr: r.u16(),
            secondary_3_ecd: r.i16(),
            secondary_4_snr: r.u16(),
            secondary_4_ecd: r.i16(),
            secondary_5_snr: r.u16(),
            secondary_5_ecd: r.i16(),
        }
    }
}

impl Lcd {
    fn write_fields(&self, w: &mut FieldWriter<'_>) {
        w.u16_padded(self.gri, 4);
        w.u16_padded(self.master_snr, 3);
        w.i16_padded(self.master_ecd, 3);
        w.u16_padded(self.secondary_1_snr, 3);
        w.i16_padded(self.secondary_1_ecd, 3);
        w.u16_padded(self.secondary_2_snr, 3);
        w.i16_padded(self.secondary_2_ecd, 3);
        w.u16_padded(self.secondary_3_snr, 3);
        w.i16_padded(self.secondary_3_ecd, 3);
        w.u16_padded(self.secondary_4_snr, 3);
        w.i16_padded(self.secondary_4_ecd, 3);
        w.u16_padded(self.secondary_5_snr, 3);
        w.i16_padded(self.secondary_5_ecd, 3);
    }
}

impl NmeaEncodable for Lcd {
    const SENTENCE_TYPE: &str = "LCD";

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

    // Fixture published in James Carroll, "Performance Analysis of an Integrated
    // GPS/Loran-C Tracking System", ION AM 2005, Fig. 3, p. 4:
    // https://www.loran.org/proceedings/Meeting2005/Session%207%20-%20eLoran%20Applications/Carroll_ILA34.pdf
    const FIXTURE: &str = "$LCLCD,9610,129,071,,,115,071,136,030,106,-191,107,-412*61";

    fn expected() -> Lcd {
        Lcd {
            gri: Some(9610),
            master_snr: Some(129),
            master_ecd: Some(71),
            secondary_2_snr: Some(115),
            secondary_2_ecd: Some(71),
            secondary_3_snr: Some(136),
            secondary_3_ecd: Some(30),
            secondary_4_snr: Some(106),
            secondary_4_ecd: Some(-191),
            secondary_5_snr: Some(107),
            secondary_5_ecd: Some(-412),
            ..Lcd::default()
        }
    }

    #[test]
    fn lcd_empty() {
        assert_eq!(Lcd::parse(&[]), Lcd::default());
        assert_eq!(Lcd::parse(&[""; 13]), Lcd::default());
    }

    #[test]
    fn lcd_encode_roundtrip() {
        let source = Lcd {
            gri: Some(87),
            master_snr: Some(5),
            master_ecd: Some(-9),
            ..Lcd::default()
        };
        let encoded = source.to_sentence("LC").expect("encode LCD");
        let frame = parse_frame(&encoded).expect("frame");
        assert_eq!(frame.fields[..3], ["0087", "005", "-009"]);
        assert_eq!(Lcd::parse(&frame.fields), source);
    }

    #[test]
    fn lcd_values_ion() {
        let frame = parse_frame(FIXTURE).expect("published ION frame");
        assert_eq!(Lcd::parse(&frame.fields), expected());
        assert_eq!(expected().encode().expect("encode fields"), frame.fields);
    }
}
