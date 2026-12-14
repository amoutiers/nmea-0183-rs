use crate::nmea::field::{FieldReader, FieldWriter, NmeaEncodable};

/// ABK - AIS addressed and binary broadcast acknowledgement.
///
/// Wire: `mmsi,channel,message_id,sequence,ack_type`
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Abk {
    /// MMSI of the addressed AIS unit, retained as text to preserve leading zeroes.
    pub mmsi: Option<String>,
    /// AIS channel of reception.
    pub channel: Option<char>,
    /// ITU-R M.1371 message identifier.
    pub message_id: Option<u8>,
    /// Message sequence number, retained as text to preserve its wire representation.
    pub sequence: Option<String>,
    /// Type of acknowledgement.
    pub ack_type: Option<u8>,
}

impl Abk {
    /// Parse fields from a decoded NMEA frame.
    /// Missing or malformed fields become `None` in the returned value.
    pub fn parse(fields: &[&str]) -> Self {
        let mut r = FieldReader::new(fields);
        Self {
            mmsi: r.string(),
            channel: r.char(),
            message_id: r.u8(),
            sequence: r.string(),
            ack_type: r.u8(),
        }
    }
}

impl Abk {
    fn write_fields(&self, w: &mut FieldWriter<'_>) {
        w.string(self.mmsi.as_deref());
        w.char(self.channel);
        w.u8(self.message_id);
        w.string(self.sequence.as_deref());
        w.u8(self.ack_type);
    }
}

impl NmeaEncodable for Abk {
    const SENTENCE_TYPE: &str = "ABK";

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
    fn abk_empty() {
        assert_eq!(Abk::parse(&[""; 5]), Abk::default());
        assert_eq!(Abk::parse(&[]), Abk::default());
    }

    #[test]
    fn abk_encode_roundtrip() {
        let original = Abk {
            mmsi: Some("000006003".into()),
            channel: Some('B'),
            message_id: Some(15),
            sequence: Some("0".into()),
            ack_type: Some(3),
        };
        let sentence = original.to_sentence("AI").expect("encode ABK");
        let frame = parse_frame(&sentence).expect("re-parse ABK");
        assert_eq!(Abk::parse(&frame.fields), original);
    }

    #[test]
    fn abk_values_ocean_signal_atb1() {
        // Ocean Signal ATB1 IEC 61162-1 test report 75936860-03, ABK test.
        // https://device.report/m/99fb76110111076f2db1da73026b991c2eb919d5296ac12a27d35cb386d4c937
        let frame = parse_frame("$AIABK,200300900,A,6,2,0*21").expect("valid ABK frame");
        let abk = Abk::parse(&frame.fields);
        assert_eq!(abk.mmsi.as_deref(), Some("200300900"));
        assert_eq!(abk.channel, Some('A'));
        assert_eq!(abk.message_id, Some(6));
        assert_eq!(abk.sequence.as_deref(), Some("2"));
        assert_eq!(abk.ack_type, Some(0));
    }
}
