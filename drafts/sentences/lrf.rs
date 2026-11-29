use crate::nmea::field::{FieldReader, FieldWriter, NmeaEncodable};

/// LRF - AIS long-range function.
///
/// Wire layout: IEC 61162-1:2024 §8.3.62.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Lrf {
    /// Sequence number shared with the interrogation.
    pub sequence: Option<u8>,
    /// MMSI of the requestor.
    pub requestor_mmsi: Option<String>,
    /// Name of the requestor.
    pub requestor_name: Option<String>,
    /// Letters identifying the information requested.
    pub requested_functions: Option<String>,
    /// One status character per function, empty in a request.
    pub reply_status: Option<String>,
}

impl Lrf {
    /// Parse decoded frame fields. Missing or malformed fields become None where applicable.
    pub fn parse(fields: &[&str]) -> Self {
        let mut r = FieldReader::new(fields);
        Self {
            sequence: r.u8(),
            requestor_mmsi: r.string(),
            requestor_name: r.string(),
            requested_functions: r.string(),
            reply_status: r.string(),
        }
    }
}

impl NmeaEncodable for Lrf {
    const SENTENCE_TYPE: &str = "LRF";

    fn encode(&self) -> Result<Vec<String>, crate::EncodeError> {
        let mut w = FieldWriter::new();
        w.u8(self.sequence);
        w.string(self.requestor_mmsi.as_deref());
        w.string(self.requestor_name.as_deref());
        w.string(self.requested_functions.as_deref());
        w.string(self.reply_status.as_deref());
        w.finish()
    }
}
