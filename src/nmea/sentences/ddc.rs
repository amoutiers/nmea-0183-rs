use crate::nmea::field::{FieldReader, FieldWriter, NmeaEncodable};

/// DDC - Display dimming control.
///
/// Supports the IEC 61162-1:2024 layout and the earlier layout without a command mode.
/// A missing command mode encodes as the four-field layout.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Ddc {
    /// Display dimming preset (D = day, K = dusk, N = night, O = off).
    pub preset: Option<char>,
    /// Display brightness percentage (00 to 99).
    pub brightness: Option<u8>,
    /// Colour palette (D = day, K = dusk, N = night, O = off).
    pub palette: Option<char>,
    /// Sentence status (R = report, C = configuration command).
    pub sentence_status: Option<char>,
    /// Command mode (O = operational, P = preset); absent in the legacy format.
    pub command_mode: Option<char>,
}

impl Ddc {
    /// Parse fields from a decoded NMEA frame.
    /// Missing or malformed fields become `None`.
    pub fn parse(fields: &[&str]) -> Self {
        let mut r = FieldReader::new(fields);
        let preset = r.char();
        let brightness = r.u8();
        let palette = r.char();
        let sentence_status = r.char();
        let command_mode = r.char();
        Self {
            preset,
            brightness,
            palette,
            sentence_status,
            command_mode,
        }
    }
}

impl Ddc {
    fn write_fields(&self, w: &mut FieldWriter<'_>) {
        w.char(self.preset);
        let brightness = self.brightness.map(|value| format!("{value:02}"));
        w.string(brightness.as_deref());
        w.char(self.palette);
        w.char(self.sentence_status);
        if self.command_mode.is_some() {
            w.char(self.command_mode);
        }
    }
}

impl NmeaEncodable for Ddc {
    const SENTENCE_TYPE: &str = "DDC";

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

    fn checksum(body: &str) -> u8 {
        body.bytes().fold(0, |value, byte| value ^ byte)
    }

    #[test]
    fn ddc_empty() {
        let original = Ddc::default();
        assert_eq!(Ddc::parse(&[]), original);
        let encoded = original.to_sentence("II").expect("encode empty DDC");
        let frame = parse_frame(&encoded).expect("parse empty DDC");
        assert_eq!(Ddc::parse(&frame.fields), original);
    }

    #[test]
    fn ddc_encode_roundtrip() {
        let ddc = Ddc {
            preset: Some('N'),
            brightness: Some(5),
            palette: Some('N'),
            sentence_status: Some('C'),
            command_mode: None,
        };

        let sentence = ddc.to_sentence("II").expect("encode legacy DDC");
        let frame = parse_frame(sentence.trim()).expect("parse legacy DDC");
        assert_eq!(frame.fields.as_slice(), ["N", "05", "N", "C"]);
        assert_eq!(Ddc::parse(&frame.fields), ddc);
    }

    #[test]
    fn ddc_values_iec_pas() {
        // Public fixture: IEC PAS 61162-103:2021, 2.2.1, example 2,
        // https://cdn.standards.iteh.ai/samples/104987/3a9990f3b9264960b6c0ed2637345655/IEC-PAS-61162-103-2021.pdf
        const FIXTURE: &str = "$IIDDC,D,75,D,C,P*7E";

        let (body, reported_checksum) = FIXTURE[1..].split_once('*').expect("checksum separator");
        assert_eq!(
            checksum(body),
            u8::from_str_radix(reported_checksum, 16).expect("hex checksum")
        );

        let frame = parse_frame(FIXTURE).expect("valid IEC DDC frame");
        let ddc = Ddc::parse(&frame.fields);

        assert_eq!(ddc.preset, Some('D'));
        assert_eq!(ddc.brightness, Some(75));
        assert_eq!(ddc.palette, Some('D'));
        assert_eq!(ddc.sentence_status, Some('C'));
        assert_eq!(ddc.command_mode, Some('P'));

        let sentence = ddc.to_sentence("II").expect("encode DDC");
        assert_eq!(sentence.trim(), FIXTURE);
        let roundtrip = parse_frame(sentence.trim()).expect("re-parse DDC");
        assert_eq!(Ddc::parse(&roundtrip.fields), ddc);
    }
}
