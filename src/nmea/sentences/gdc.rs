use crate::nmea::field::{FieldReader, FieldWriter, NmeaEncodable};

/// GDC - GNSS differential correction for one satellite.
///
/// Wire layout: IEC 61162-1:2024 §8.3.39.
/// The enclosing frame carries the constellation talker ID. This type keeps
/// the raw epoch and signal identifier. Callers interpret the constellation
/// time scale and signal table.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Gdc {
    /// Sentence count in this response.
    pub total_sentences: Option<u8>,
    /// Index in this response.
    pub sentence_number: Option<u8>,
    /// Satellites with corrections across all constellations.
    pub total_satellites: Option<u32>,
    /// Satellite identifier in the constellation named by the talker.
    pub satellite_id: Option<u16>,
    /// Correction in metres.
    pub pseudorange_correction_m: Option<f32>,
    /// Constellation-specific issue of correction data.
    pub issue_of_data: Option<u32>,
    /// Time of week, or GLONASS time of day, in seconds.
    pub epoch_time_s: Option<u32>,
    /// Modified Z-count in seconds.
    pub modified_z_count_s: Option<f32>,
    /// User differential range error in metres.
    pub udre_m: Option<f32>,
    /// Hexadecimal signal or channel identifier.
    pub signal_id: Option<char>,
}

impl Gdc {
    /// Parse decoded frame fields. Missing or malformed fields become None where applicable.
    pub fn parse(fields: &[&str]) -> Self {
        let mut r = FieldReader::new(fields);
        Self {
            total_sentences: r.u8(),
            sentence_number: r.u8(),
            total_satellites: r.u32(),
            satellite_id: r.u16(),
            pseudorange_correction_m: r.f32(),
            issue_of_data: r.u32(),
            epoch_time_s: r.u32(),
            modified_z_count_s: r.f32(),
            udre_m: r.f32(),
            signal_id: r.char(),
        }
    }
}

impl Gdc {
    fn write_fields(&self, w: &mut FieldWriter<'_>) {
        w.u8(self.total_sentences);
        w.u8(self.sentence_number);
        w.u32(self.total_satellites);
        w.u16(self.satellite_id);
        w.f32(self.pseudorange_correction_m);
        w.u32(self.issue_of_data);
        w.u32(self.epoch_time_s);
        w.f32(self.modified_z_count_s);
        w.f32(self.udre_m);
        w.char(self.signal_id);
    }
}

impl NmeaEncodable for Gdc {
    const SENTENCE_TYPE: &str = "GDC";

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

    // Synthetic fixture based on IEC 61162-1:2024 §8.3.39.
    const FIXTURE: &str = "$GPGDC,10,3,10,24,-12.75,133,345600,160.2,2.5,5*62";

    fn expected() -> Gdc {
        Gdc {
            total_sentences: Some(10),
            sentence_number: Some(3),
            total_satellites: Some(10),
            satellite_id: Some(24),
            pseudorange_correction_m: Some(-12.75),
            issue_of_data: Some(133),
            epoch_time_s: Some(345600),
            modified_z_count_s: Some(160.2),
            udre_m: Some(2.5),
            signal_id: Some('5'),
        }
    }

    #[test]
    fn gdc_empty() {
        assert_eq!(Gdc::parse(&[]), Gdc::default());
        let encoded = Gdc::default()
            .to_sentence("GP")
            .expect("encode empty fields");
        let frame = parse_frame(&encoded).expect("parse empty frame");
        assert_eq!(Gdc::parse(&frame.fields), Gdc::default());
    }

    #[test]
    fn gdc_encode_roundtrip() {
        let original = expected();
        let encoded = original.to_sentence("GP").expect("encode");
        assert_eq!(encoded.trim_end(), FIXTURE);
        let frame = parse_frame(&encoded).expect("parse encoded frame");
        assert_eq!(original.encode().expect("encode fields"), frame.fields);
        assert_eq!(Gdc::parse(&frame.fields), original);
    }

    #[test]
    fn gdc_malformed_correction_synthetic() {
        // Synthetic fixture based on IEC 61162-1:2024 §8.3.39.
        let fixture = "$GPGDC,10,3,10,24,NaN,133,345600,160.2,2.5,5*01";
        let frame = parse_frame(fixture).expect("fixture checksum");
        let expected = Gdc {
            total_sentences: Some(10),
            sentence_number: Some(3),
            total_satellites: Some(10),
            satellite_id: Some(24),
            pseudorange_correction_m: None,
            issue_of_data: Some(133),
            epoch_time_s: Some(345600),
            modified_z_count_s: Some(160.2),
            udre_m: Some(2.5),
            signal_id: Some('5'),
        };
        assert_eq!(Gdc::parse(&frame.fields), expected);
    }

    #[test]
    fn gdc_values_synthetic() {
        let frame = parse_frame(FIXTURE).expect("fixture checksum");
        assert_eq!(frame.sentence_type, "GDC");
        assert_eq!(Gdc::parse(&frame.fields), expected());
    }
}
