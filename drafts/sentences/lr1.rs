use crate::nmea::field::{FieldReader, FieldWriter, NmeaEncodable};

/// LR1 - First AIS long-range reply.
///
/// Wire layout: IEC 61162-1:2024 §8.3.59.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Lr1 {
    /// Interrogation sequence number.
    pub sequence: Option<u8>,
    /// MMSI of the responder.
    pub responder_mmsi: Option<String>,
    /// MMSI of the requestor and destination of this reply.
    pub requestor_mmsi: Option<String>,
    /// Ship name as transmitted, including any wire escapes.
    pub ship_name: Option<String>,
    /// Radio call sign as transmitted.
    pub call_sign: Option<String>,
    /// Nine-digit IMO field as transmitted.
    pub imo_number: Option<String>,
}

impl Lr1 {
    /// Parse decoded frame fields. Missing or malformed fields become None where applicable.
    pub fn parse(fields: &[&str]) -> Self {
        let mut r = FieldReader::new(fields);
        Self {
            sequence: r.u8(),
            responder_mmsi: r.string(),
            requestor_mmsi: r.string(),
            ship_name: r.string(),
            call_sign: r.string(),
            imo_number: r.string(),
        }
    }
}

impl NmeaEncodable for Lr1 {
    const SENTENCE_TYPE: &str = "LR1";

    fn encode(&self) -> Result<Vec<String>, crate::EncodeError> {
        let mut w = FieldWriter::new();
        w.u8(self.sequence);
        w.string(self.responder_mmsi.as_deref());
        w.string(self.requestor_mmsi.as_deref());
        w.string(self.ship_name.as_deref());
        w.string(self.call_sign.as_deref());
        w.string(self.imo_number.as_deref());
        w.finish()
    }
}
