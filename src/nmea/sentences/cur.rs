use crate::nmea::field::{FieldReader, FieldWriter, NmeaEncodable};

/// CUR — Water Current Layer.
///
/// Layout from IEC 61162-1:2024, §8.3.24.
///
/// Wire: `validity,dataset,layer,depth,direction,T/R,speed,reference_depth,heading,T/M,speed_reference`
///
/// Some specification templates show a terminal comma after `speed_reference`.
/// Parsing ignores that extra empty field; encoding emits the eleven defined fields.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Cur {
    /// `A` = valid, `V` = invalid.
    pub validity: Option<char>,
    /// Identifies measurements from the same measurement instance.
    pub data_set_number: Option<u8>,
    /// Current-measurement layer number.
    pub layer_number: Option<u8>,
    /// Current depth in metres.
    pub depth: Option<f32>,
    /// Current direction in degrees.
    pub direction: Option<f32>,
    /// Direction reference: true (`T`) or relative (`R`).
    pub direction_reference: Option<char>,
    /// Current speed in knots.
    pub speed: Option<f32>,
    /// Reference-layer depth in metres.
    pub reference_depth: Option<f32>,
    /// Heading in degrees.
    pub heading: Option<f32>,
    /// Heading reference: true (`T`) or magnetic (`M`).
    pub heading_reference: Option<char>,
    /// Speed reference: bottom track (`B`), water track (`W`), or positioning system (`P`).
    pub speed_reference: Option<char>,
}

impl Cur {
    /// Parse fields from a decoded NMEA frame.
    /// Missing or malformed fields become `None`.
    pub fn parse(fields: &[&str]) -> Self {
        let mut r = FieldReader::new(fields);
        Self {
            validity: r.char(),
            data_set_number: r.u8(),
            layer_number: r.u8(),
            depth: r.f32(),
            direction: r.f32(),
            direction_reference: r.char(),
            speed: r.f32(),
            reference_depth: r.f32(),
            heading: r.f32(),
            heading_reference: r.char(),
            speed_reference: r.char(),
        }
    }
}

impl Cur {
    fn write_fields(&self, w: &mut FieldWriter<'_>) {
        w.char(self.validity);
        w.u8(self.data_set_number);
        w.u8(self.layer_number);
        w.f32(self.depth);
        w.f32(self.direction);
        w.char(self.direction_reference);
        w.f32(self.speed);
        w.f32(self.reference_depth);
        w.f32(self.heading);
        w.char(self.heading_reference);
        w.char(self.speed_reference);
    }
}

impl NmeaEncodable for Cur {
    const SENTENCE_TYPE: &str = "CUR";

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
    fn cur_empty() {
        assert_eq!(Cur::parse(&[]), Cur::default());
        assert_eq!(Cur::parse(&[""; 11]), Cur::default());
    }

    #[test]
    fn cur_encode_roundtrip() {
        let original = Cur {
            validity: Some('A'),
            data_set_number: Some(7),
            layer_number: Some(3),
            depth: Some(25.0),
            direction: Some(270.0),
            direction_reference: Some('T'),
            speed: Some(2.5),
            speed_reference: Some('B'),
            ..Cur::default()
        };
        let sentence = original.to_sentence("WI").expect("encode CUR");
        let frame = parse_frame(&sentence).expect("re-parse CUR");
        assert_eq!(Cur::parse(&frame.fields), original);
    }

    #[test]
    fn cur_values_aanderaa_seaguardii() {
        // Fixture published in Aanderaa TD 303 SeaGuardII Platform Operating Manual, p. 48, §5.4:
        // https://www.xylem.com/siteassets/brand/aanderaa/resources/manual/td303-seaguard-ii-platform.pdf
        const FIXTURE: &str = "$WICUR,A,0,0,0.000000,295.695587,T,5.222386,0.000000,0.000000,T,B*6F";

        let body = FIXTURE
            .strip_prefix('$')
            .and_then(|sentence| sentence.split_once('*').map(|(body, _)| body))
            .expect("NMEA fixture has body and checksum");
        let checksum = body.bytes().fold(0u8, |checksum, byte| checksum ^ byte);
        assert_eq!(checksum, 0x6F);

        let frame = parse_frame(FIXTURE).expect("valid SeaGuardII CUR frame");
        let cur = Cur::parse(&frame.fields);

        assert_eq!(cur.validity, Some('A'));
        assert_eq!(cur.data_set_number, Some(0));
        assert_eq!(cur.layer_number, Some(0));
        assert!((cur.depth.expect("depth") - 0.0).abs() < 0.000_1);
        assert!((cur.direction.expect("direction") - 295.695_6).abs() < 0.000_1);
        assert_eq!(cur.direction_reference, Some('T'));
        assert!((cur.speed.expect("speed") - 5.222386).abs() < 0.000_1);
        assert!((cur.reference_depth.expect("reference depth") - 0.0).abs() < 0.000_1);
        assert!((cur.heading.expect("heading") - 0.0).abs() < 0.000_1);
        assert_eq!(cur.heading_reference, Some('T'));
        assert_eq!(cur.speed_reference, Some('B'));

        let sentence = cur.to_sentence("WI").expect("encode CUR");
        let frame = parse_frame(sentence.trim()).expect("re-parse CUR");
        let reparsed = Cur::parse(&frame.fields);

        assert_eq!(reparsed, cur);
    }
}
