use crate::nmea::field::{FieldReader, FieldWriter, NmeaEncodable};

/// TRL - AIS transmitter non-functioning log.
///
/// Wire: `total,entry,sequence,switch_off_date,switch_off_time,switch_on_date,switch_on_time,reason`
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Trl {
    /// Total number of log entries; the wire format permits values such as 10.
    pub total_log_entries: Option<u8>,
    /// Entry number within the non-functioning log.
    pub log_entry_number: Option<u8>,
    /// Textual sequential message identifier, preserving any leading zeroes.
    pub sequence_id: Option<String>,
    /// Date the transmitter was switched off, preserved in its wire format.
    pub switch_off_date: Option<String>,
    /// UTC time the transmitter was switched off, preserved in its wire format.
    pub switch_off_time: Option<String>,
    /// Date the transmitter was switched on, preserved in its wire format.
    pub switch_on_date: Option<String>,
    /// UTC time the transmitter was switched on, preserved in its wire format.
    pub switch_on_time: Option<String>,
    pub reason_code: Option<u8>,
}

impl Trl {
    /// Parse fields from a decoded NMEA frame.
    /// Missing or malformed fields become `None`.
    pub fn parse(fields: &[&str]) -> Self {
        let mut r = FieldReader::new(fields);
        Self {
            total_log_entries: r.u8(),
            log_entry_number: r.u8(),
            sequence_id: r.string(),
            switch_off_date: r.string(),
            switch_off_time: r.string(),
            switch_on_date: r.string(),
            switch_on_time: r.string(),
            reason_code: r.u8(),
        }
    }
}

impl Trl {
    fn write_fields(&self, w: &mut FieldWriter<'_>) {
        w.u8(self.total_log_entries);
        w.u8(self.log_entry_number);
        w.string(self.sequence_id.as_deref());
        w.string(self.switch_off_date.as_deref());
        w.string(self.switch_off_time.as_deref());
        w.string(self.switch_on_date.as_deref());
        w.string(self.switch_on_time.as_deref());
        w.u8(self.reason_code);
    }
}

impl NmeaEncodable for Trl {
    const SENTENCE_TYPE: &str = "TRL";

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
    fn trl_empty() {
        assert_eq!(Trl::parse(&[]), Trl::default());
        assert_eq!(Trl::parse(&[""; 8]), Trl::default());
        assert_eq!(Trl::default().encode().expect("empty fields"), [""; 8]);
    }

    #[test]
    fn trl_encode_roundtrip() {
        let original = Trl {
            total_log_entries: Some(12),
            switch_off_date: Some("01022025".into()),
            switch_on_date: Some("03022025".into()),
            ..Default::default()
        };
        let encoded = original.to_sentence("AI").expect("encode");
        let frame = parse_frame(&encoded).expect("encoded frame checksum");
        assert_eq!(Trl::parse(&frame.fields), original);
    }

    #[test]
    fn trl_fields_ocean_signal() {
        let frame = parse_frame("$AITRL,10,2,2,12122019,153000,12122019,155100,1*75")
            .expect("fixture checksum");
        let decoded = Trl::parse(&frame.fields);
        assert_eq!(decoded.total_log_entries, Some(10));
        assert_eq!(decoded.encode().expect("encode fields"), frame.fields);
    }
}
