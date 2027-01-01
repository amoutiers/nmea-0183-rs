use crate::nmea::field::{FieldReader, FieldWriter, NmeaEncodable};

/// AIR - AIS interrogation request (NMEA 0183 3.01, with the later channel and response-slot fields).
///
/// Wire: `station_1_mmsi,message_1_1,subsection_1_1,message_1_2,subsection_1_2,station_2_mmsi,message_2_1,subsection_2_1[,channel,slot_1_1,slot_1_2,slot_2_1]`
///
/// Twelve-field layout: Furuno FA-170 installation manual, appendix 2,
/// <https://www.manualslib.com/manual/1216545/Furuno-Fa-170.html?page=48>.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Air {
    /// MMSI of the first interrogated station, retained as text to preserve leading zeroes.
    pub station_1_mmsi: Option<String>,
    /// First requested ITU-R M.1371 message from station 1.
    pub station_1_message_1: Option<String>,
    /// Optional sub-section of the first requested message from station 1.
    pub station_1_message_1_subsection: Option<String>,
    /// Second requested ITU-R M.1371 message from station 1.
    pub station_1_message_2: Option<String>,
    /// Optional sub-section of the second requested message from station 1.
    pub station_1_message_2_subsection: Option<String>,
    /// MMSI of the second interrogated station, retained as text to preserve leading zeroes.
    pub station_2_mmsi: Option<String>,
    /// Requested ITU-R M.1371 message from station 2.
    pub station_2_message_1: Option<String>,
    /// Optional sub-section of the requested message from station 2.
    pub station_2_message_1_subsection: Option<String>,
    /// Channel used for the interrogation.
    pub channel: Option<char>,
    /// Response slot for the first message requested from station 1.
    pub station_1_message_1_slot: Option<String>,
    /// Response slot for the second message requested from station 1.
    pub station_1_message_2_slot: Option<String>,
    /// Response slot for the message requested from station 2.
    pub station_2_message_1_slot: Option<String>,
}

impl Air {
    /// Parse fields from a decoded NMEA frame.
    /// Missing or malformed fields become `None` in the returned value.
    pub fn parse(fields: &[&str]) -> Self {
        let mut r = FieldReader::new(fields);
        Self {
            station_1_mmsi: r.string(),
            station_1_message_1: r.string(),
            station_1_message_1_subsection: r.string(),
            station_1_message_2: r.string(),
            station_1_message_2_subsection: r.string(),
            station_2_mmsi: r.string(),
            station_2_message_1: r.string(),
            station_2_message_1_subsection: r.string(),
            channel: r.char(),
            station_1_message_1_slot: r.string(),
            station_1_message_2_slot: r.string(),
            station_2_message_1_slot: r.string(),
        }
    }
}

impl Air {
    fn write_fields(&self, w: &mut FieldWriter<'_>) {
        w.string(self.station_1_mmsi.as_deref());
        w.string(self.station_1_message_1.as_deref());
        w.string(self.station_1_message_1_subsection.as_deref());
        w.string(self.station_1_message_2.as_deref());
        w.string(self.station_1_message_2_subsection.as_deref());
        w.string(self.station_2_mmsi.as_deref());
        w.string(self.station_2_message_1.as_deref());
        w.string(self.station_2_message_1_subsection.as_deref());
        if self.channel.is_some()
            || self.station_1_message_1_slot.is_some()
            || self.station_1_message_2_slot.is_some()
            || self.station_2_message_1_slot.is_some()
        {
            w.char(self.channel);
            w.string(self.station_1_message_1_slot.as_deref());
            w.string(self.station_1_message_2_slot.as_deref());
            w.string(self.station_2_message_1_slot.as_deref());
        }
    }
}

impl NmeaEncodable for Air {
    const SENTENCE_TYPE: &str = "AIR";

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
    fn air_empty() {
        assert_eq!(Air::parse(&[""; 8]), Air::default());
        assert_eq!(Air::parse(&[]), Air::default());
    }

    #[test]
    fn air_encode_roundtrip() {
        let original = Air {
            station_1_mmsi: Some("000005002".into()),
            station_1_message_1: Some("3".into()),
            station_1_message_1_subsection: Some("1".into()),
            station_1_message_2: Some("5".into()),
            station_1_message_2_subsection: Some("2".into()),
            station_2_mmsi: Some("000007001".into()),
            station_2_message_1: Some("15".into()),
            station_2_message_1_subsection: Some("3".into()),
            channel: Some('A'),
            station_1_message_1_slot: Some("10".into()),
            station_1_message_2_slot: Some("20".into()),
            station_2_message_1_slot: Some("30".into()),
        };
        let sentence = original.to_sentence("AI").expect("encode AIR");
        let frame = parse_frame(&sentence).expect("re-parse AIR");
        assert_eq!(Air::parse(&frame.fields), original);
    }

    #[test]
    fn air_values_bsh() {
        // BSH AIS test report 734.2/0048-1/2003, test AIAIR_35_5.sst.
        // https://fccid.io/Q8Z13EAQ8Z/Test-Report/X-Pack-DS-BSH-Report-346124
        // The report includes an extra trailing empty field. The checksum was recomputed.
        let frame = parse_frame("$AIAIR,000005002,3,,5,,000007001,5,,*4C").expect("valid AIR frame");
        let air = Air::parse(&frame.fields);
        assert_eq!(air.station_1_mmsi.as_deref(), Some("000005002"));
        assert_eq!(air.station_1_message_1.as_deref(), Some("3"));
        assert_eq!(air.station_1_message_1_subsection, None);
        assert_eq!(air.station_1_message_2.as_deref(), Some("5"));
        assert_eq!(air.station_1_message_2_subsection, None);
        assert_eq!(air.station_2_mmsi.as_deref(), Some("000007001"));
        assert_eq!(air.station_2_message_1.as_deref(), Some("5"));
        assert_eq!(air.station_2_message_1_subsection, None);
    }
}
