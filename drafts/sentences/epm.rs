use crate::nmea::field::{FieldReader, FieldWriter, NmeaEncodable};

/// EPM - Command or report a long equipment property value.
///
/// Wire layout: IEC 61162-1:2024 §8.3.32.
/// Each value represents one sentence. Assembling a property uses the fragment numbers.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Epm {
    /// Message fragment count.
    pub total_sentences: Option<u32>,
    /// Index in the message.
    pub sentence_number: Option<u32>,
    /// Identifier shared by the fragments of a message.
    pub message_id: Option<u32>,
    /// Configuration command (C) or status report (R).
    pub status: Option<char>,
    /// Talker ID of the equipment to which the property applies.
    pub equipment_type: Option<String>,
    /// Equipment-specific identifier, such as a zero-padded MMSI.
    pub equipment_id: Option<String>,
    /// Property identifier defined by the equipment standard.
    pub property_id: Option<u32>,
    /// One part of the wire-escaped value in transmission order.
    pub value_fragment: Option<String>,
}

impl Epm {
    /// Parse decoded frame fields. Missing or malformed fields become None where applicable.
    pub fn parse(fields: &[&str]) -> Self {
        let mut r = FieldReader::new(fields);
        Self {
            total_sentences: r.u32(),
            sentence_number: r.u32(),
            message_id: r.u32(),
            status: r.char(),
            equipment_type: r.string(),
            equipment_id: r.string(),
            property_id: r.u32(),
            value_fragment: r.string(),
        }
    }
}

impl NmeaEncodable for Epm {
    const SENTENCE_TYPE: &str = "EPM";

    fn encode(&self) -> Result<Vec<String>, crate::EncodeError> {
        let mut w = FieldWriter::new();
        w.string(
            self.total_sentences
                .map(|value| format!("{value:02}"))
                .as_deref(),
        );
        w.string(
            self.sentence_number
                .map(|value| format!("{value:02}"))
                .as_deref(),
        );
        w.string(
            self.message_id
                .map(|value| format!("{value:02}"))
                .as_deref(),
        );
        w.char(self.status);
        w.string(self.equipment_type.as_deref());
        w.string(self.equipment_id.as_deref());
        w.u32(self.property_id);
        w.string(self.value_fragment.as_deref());
        w.finish()
    }
}
