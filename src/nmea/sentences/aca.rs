use crate::nmea::field::{FieldReader, FieldWriter, NmeaEncodable};

/// ACA — AIS Regional Channel Assignment Message.
///
/// Layout from IEC 61162-1:2024, §8.3.5.
/// The sequence number associates an ACA with its following ACS, when present.
///
/// Wire: `sequence,NE lat,NS,NE lon,EW,SW lat,NS,SW lon,EW,transition zone,
/// channel A,A bandwidth,channel B,B bandwidth,TX/RX mode,power,source,in use,time`
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Aca {
    pub sequence: Option<u8>,
    /// Northeast latitude in raw NMEA `DDMM.MMMM` form.
    pub ne_lat: Option<f64>,
    pub ne_ns: Option<char>,
    /// Northeast longitude in raw NMEA `DDDMM.MMMM` form.
    pub ne_lon: Option<f64>,
    pub ne_ew: Option<char>,
    /// Southwest latitude in raw NMEA `DDMM.MMMM` form.
    pub sw_lat: Option<f64>,
    pub sw_ns: Option<char>,
    /// Southwest longitude in raw NMEA `DDDMM.MMMM` form.
    pub sw_lon: Option<f64>,
    pub sw_ew: Option<char>,
    pub transition_zone_size: Option<u8>,
    pub channel_a: Option<u16>,
    pub channel_a_bandwidth: Option<u8>,
    pub channel_b: Option<u16>,
    pub channel_b_bandwidth: Option<u8>,
    pub tx_rx_mode: Option<u8>,
    pub power_level: Option<u8>,
    pub information_source: Option<char>,
    pub in_use_flag: Option<u8>,
    /// UTC time of the in-use change, preserved as `HHMMSS.SS` text.
    pub in_use_change_time: Option<String>,
}

impl Aca {
    /// Parse fields from a decoded NMEA frame.
    /// Missing or malformed fields become `None`.
    pub fn parse(fields: &[&str]) -> Self {
        let mut r = FieldReader::new(fields);
        Self {
            sequence: r.u8(),
            ne_lat: r.f64(),
            ne_ns: r.char(),
            ne_lon: r.f64(),
            ne_ew: r.char(),
            sw_lat: r.f64(),
            sw_ns: r.char(),
            sw_lon: r.f64(),
            sw_ew: r.char(),
            transition_zone_size: r.u8(),
            channel_a: r.u16(),
            channel_a_bandwidth: r.u8(),
            channel_b: r.u16(),
            channel_b_bandwidth: r.u8(),
            tx_rx_mode: r.u8(),
            power_level: r.u8(),
            information_source: r.char(),
            in_use_flag: r.u8(),
            in_use_change_time: r.string(),
        }
    }
}

impl Aca {
    fn write_fields(&self, w: &mut FieldWriter<'_>) {
        w.u8(self.sequence);
        w.lat(self.ne_lat);
        w.char(self.ne_ns);
        w.lon(self.ne_lon);
        w.char(self.ne_ew);
        w.lat(self.sw_lat);
        w.char(self.sw_ns);
        w.lon(self.sw_lon);
        w.char(self.sw_ew);
        w.u8(self.transition_zone_size);
        w.string(self.channel_a.map(|value| format!("{value:04}")).as_deref());
        w.u8(self.channel_a_bandwidth);
        w.string(self.channel_b.map(|value| format!("{value:04}")).as_deref());
        w.u8(self.channel_b_bandwidth);
        w.u8(self.tx_rx_mode);
        w.u8(self.power_level);
        w.char(self.information_source);
        w.u8(self.in_use_flag);
        w.string(self.in_use_change_time.as_deref());
    }
}

impl NmeaEncodable for Aca {
    const SENTENCE_TYPE: &'static str = "ACA";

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
    fn aca_empty() {
        assert_eq!(Aca::parse(&[]), Aca::default());
        assert_eq!(Aca::parse(&[""; 19]), Aca::default());
    }

    #[test]
    fn aca_encode_roundtrip() {
        let original = Aca {
            sequence: Some(3),
            ne_lat: Some(5200.0),
            ne_ns: Some('N'),
            ne_lon: Some(200.0),
            ne_ew: Some('W'),
            sw_lat: Some(5000.0),
            sw_ns: Some('N'),
            sw_lon: Some(300.0),
            sw_ew: Some('W'),
            channel_a: Some(87),
            channel_b: Some(88),
            ..Aca::default()
        };
        let sentence = original.to_sentence("AI").expect("encode ACA");
        let frame = parse_frame(&sentence).expect("re-parse ACA");
        assert_eq!(frame.fields[10], "0087");
        assert_eq!(frame.fields[12], "0088");
        assert_eq!(Aca::parse(&frame.fields), original);
    }

    #[test]
    fn aca_values_jrc_jhs_183() {
        // Fixture published in JRC JHS-183 test report 75918046, p. 36:
        // https://fcc.report/FCC-ID/CKEJHS-183/1846406.pdf
        const FIXTURE: &str =
            "$AIACA,8,5200.0,N,00200.0,W,5000.0,N,00300.0,W,1,2088,0,2060,0,0,1,B,1,103300.00*36";

        let frame = parse_frame(FIXTURE).expect("valid JRC JHS-183 ACA frame");
        let aca = Aca::parse(&frame.fields);

        assert_eq!(aca.sequence, Some(8));
        assert_eq!(aca.ne_lat, Some(5200.0));
        assert_eq!(aca.ne_ns, Some('N'));
        assert_eq!(aca.ne_lon, Some(200.0));
        assert_eq!(aca.ne_ew, Some('W'));
        assert_eq!(aca.sw_lat, Some(5000.0));
        assert_eq!(aca.sw_ns, Some('N'));
        assert_eq!(aca.sw_lon, Some(300.0));
        assert_eq!(aca.sw_ew, Some('W'));
        assert_eq!(aca.transition_zone_size, Some(1));
        assert_eq!(aca.channel_a, Some(2088));
        assert_eq!(aca.channel_a_bandwidth, Some(0));
        assert_eq!(aca.channel_b, Some(2060));
        assert_eq!(aca.channel_b_bandwidth, Some(0));
        assert_eq!(aca.tx_rx_mode, Some(0));
        assert_eq!(aca.power_level, Some(1));
        assert_eq!(aca.information_source, Some('B'));
        assert_eq!(aca.in_use_flag, Some(1));
        assert_eq!(aca.in_use_change_time.as_deref(), Some("103300.00"));

        let sentence = aca.to_sentence("AI").expect("encode ACA");
        assert_eq!(sentence.trim(), FIXTURE);
        let frame = parse_frame(sentence.trim()).expect("re-parse ACA");
        assert_eq!(Aca::parse(&frame.fields), aca);
    }
}
