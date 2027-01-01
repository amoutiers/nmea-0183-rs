use crate::nmea::field::{FieldReader, FieldWriter, NmeaEncodable};

/// A single tracked target entry within a TLB sentence.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct TlbTarget {
    /// Target number (1 to 1023). The wire field is decimal: `2.0` reads as 2.
    pub number: Option<u16>,
    /// Target label.
    pub label: Option<String>,
}

/// TLB — Target Label.
///
/// Wire: repeating pairs `number,label[,number,label,…]`
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Tlb {
    /// Target number/label pairs (variable length).
    pub targets: Vec<TlbTarget>,
}

impl Tlb {
    /// Parse fields from a decoded NMEA frame.
    /// Missing or malformed fields become `None` in the returned value.
    pub fn parse(fields: &[&str]) -> Self {
        let targets = fields
            .chunks(2)
            .map(|group| {
                let mut r = FieldReader::new(group);
                TlbTarget {
                    number: r.u16_from_decimal(),
                    label: r.string(),
                }
            })
            .collect();
        Self { targets }
    }
}

impl Tlb {
    fn write_fields(&self, w: &mut FieldWriter<'_>) {
        for t in &self.targets {
            w.u16(t.number);
            w.string(t.label.as_deref());
        }
    }
}

impl NmeaEncodable for Tlb {
    const SENTENCE_TYPE: &str = "TLB";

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
    fn tlb_decimal_number_gonmea() {
        let line = "$CDTLB,1,XXX,2.0,YYY*41";
        let frame = parse_frame(line).expect("valid");
        let parsed = Tlb::parse(&frame.fields);
        assert_eq!(parsed.targets[1].number, Some(2));
        assert_eq!(parsed.to_sentence("CD").expect("encode").trim(), "$CDTLB,1,XXX,2,YYY*5F");
    }

    #[test]
    fn tlb_empty() {
        let s = Tlb { targets: vec![] }.to_sentence("RA").expect("encode");
        let f = parse_frame(s.trim()).expect("valid");
        let t = Tlb::parse(&f.fields);
        assert!(t.targets.is_empty());
    }

    #[test]
    fn tlb_encode_roundtrip() {
        let original = Tlb {
            targets: vec![
                TlbTarget {
                    number: Some(1),
                    label: Some("ALPHA".to_string()),
                },
                TlbTarget {
                    number: Some(2),
                    label: Some("BETA".to_string()),
                },
            ],
        };
        let sentence = original.to_sentence("RA").expect("encode");
        let frame = parse_frame(sentence.trim()).expect("re-parse");
        let parsed = Tlb::parse(&frame.fields);
        assert_eq!(original, parsed);
    }

    #[test]
    fn tlb_number_above_255_synthetic() {
        let line = "$RATLB,1023,XXX*11";
        let frame = parse_frame(line).expect("valid");
        let parsed = Tlb::parse(&frame.fields);
        assert_eq!(parsed.targets[0].number, Some(1023));
        assert_eq!(parsed.to_sentence("RA").expect("encode").trim(), line);
    }

    #[test]
    fn tlb_ratlb_gonmea() {
        let f = parse_frame("$RATLB,1,XXX*20").expect("valid TLB");
        let t = Tlb::parse(&f.fields);
        assert_eq!(t.targets.len(), 1);
        assert_eq!(t.targets[0].number, Some(1));
        assert_eq!(t.targets[0].label, Some("XXX".to_string()));
    }
}
