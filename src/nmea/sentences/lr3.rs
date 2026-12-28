use crate::nmea::field::{FieldReader, FieldWriter, NmeaEncodable};

/// LR3 - AIS long-range reply sentence 3.
///
/// Wire: `sequence,mmsi,destination,eta_date,eta_time,draught,ship_cargo_type,ship_length,ship_breadth,ship_type,persons`
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Lr3 {
    /// Sequence number, retained as text to preserve its wire representation.
    pub sequence: Option<String>,
    /// MMSI of the responder, retained as text to preserve leading zeroes.
    pub mmsi: Option<String>,
    /// Voyage destination, 1 to 20 characters.
    pub destination: Option<String>,
    /// ETA date (`DDMMYY`), retained as text to preserve leading zeroes.
    pub eta_date: Option<String>,
    /// ETA time (`HHMMSS.SS`), retained as text to preserve its wire representation.
    pub eta_time: Option<String>,
    /// Maximum static draught in metres.
    pub draught: Option<f32>,
    /// Ship/cargo code, retained as text because public references disagree on its numeric form.
    pub ship_cargo_type: Option<String>,
    /// Ship length in metres.
    pub ship_length: Option<f32>,
    /// Ship breadth in metres.
    pub ship_breadth: Option<f32>,
    /// AIS ship type.
    pub ship_type: Option<f32>,
    /// Persons on board (0 to 8191).
    pub persons: Option<u16>,
}

impl Lr3 {
    /// Parse fields from a decoded NMEA frame.
    /// Missing or malformed fields become `None`.
    pub fn parse(fields: &[&str]) -> Self {
        let mut r = FieldReader::new(fields);
        Self {
            sequence: r.string(),
            mmsi: r.string(),
            destination: r.string(),
            eta_date: r.string(),
            eta_time: r.string(),
            draught: r.f32(),
            ship_cargo_type: r.string(),
            ship_length: r.f32(),
            ship_breadth: r.f32(),
            ship_type: r.f32(),
            persons: r.u16(),
        }
    }
}

impl Lr3 {
    fn write_fields(&self, w: &mut FieldWriter<'_>) {
        w.string(self.sequence.as_deref());
        w.string(self.mmsi.as_deref());
        w.string(self.destination.as_deref());
        w.string(self.eta_date.as_deref());
        w.string(self.eta_time.as_deref());
        w.f32(self.draught);
        w.string(self.ship_cargo_type.as_deref());
        w.f32(self.ship_length);
        w.f32(self.ship_breadth);
        w.f32(self.ship_type);
        w.u16(self.persons);
    }
}

impl NmeaEncodable for Lr3 {
    const SENTENCE_TYPE: &str = "LR3";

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
    fn lr3_empty() {
        assert_eq!(Lr3::parse(&[]), Lr3::default());
        assert_eq!(Lr3::parse(&[""; 11]), Lr3::default());
        assert_eq!(Lr3::default().encode().expect("empty fields"), [""; 11]);
    }

    #[test]
    fn lr3_encode_roundtrip() {
        let original = Lr3 {
            sequence: Some("5".into()),
            ship_length: Some(12.5),
            ship_breadth: Some(4.5),
            ship_type: Some(31.0),
            ..Default::default()
        };
        let encoded = original.to_sentence("AI").expect("encode");
        let frame = parse_frame(&encoded).expect("encoded frame checksum");
        assert_eq!(Lr3::parse(&frame.fields), original);
    }

    #[test]
    fn lr3_fields_ocean_signal() {
        let frame = parse_frame(
            "$AILR3,6,777888999,SOUTHAMPTON,111219,140000.00,8.0,52,50.0,10.0,52.0,90*40",
        )
        .expect("fixture checksum");
        let decoded = Lr3::parse(&frame.fields);
        assert_eq!(decoded.persons, Some(90));
        assert_eq!(
            decoded.encode().expect("encode fields"),
            "6,777888999,SOUTHAMPTON,111219,140000.00,8,52,50,10,52,90"
                .split(',')
                .collect::<Vec<_>>()
        );
    }
}
