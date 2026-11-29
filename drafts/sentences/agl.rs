use crate::nmea::field::{FieldReader, FieldWriter, NmeaEncodable};

/// An entry in a functional alert group.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct AglEntry {
    /// System Function ID of the alert source.
    pub source_sfi: Option<String>,
    /// Manufacturer mnemonic.
    pub manufacturer: Option<String>,
    /// Alert identifier.
    pub alert_id: Option<u32>,
    /// Alert instance, zero for the group header.
    pub instance: Option<u32>,
}

/// AGL - Functional alert group list.
///
/// Wire layout: IEC 61162-1:2024 §8.3.9.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Agl {
    /// Message fragment count.
    pub total_sentences: Option<u8>,
    /// Index in the message.
    pub sentence_number: Option<u8>,
    /// Sequential message identifier.
    pub message_id: Option<u8>,
    /// Alert entries in wire order. The first entry of the message is its group header.
    pub entries: Vec<AglEntry>,
}

impl Agl {
    /// Parse decoded frame fields. Missing or malformed fields become None where applicable.
    pub fn parse(fields: &[&str]) -> Self {
        let mut r = FieldReader::new(fields);
        let entries = fields
            .get(3..)
            .unwrap_or_default()
            .chunks(4)
            .map(|entry| {
                let mut r = FieldReader::new(entry);
                AglEntry {
                    source_sfi: r.string(),
                    manufacturer: r.string(),
                    alert_id: r.u32(),
                    instance: r.u32(),
                }
            })
            .collect();
        Self {
            total_sentences: r.u8(),
            sentence_number: r.u8(),
            message_id: r.u8(),
            entries,
        }
    }
}

impl NmeaEncodable for Agl {
    const SENTENCE_TYPE: &str = "AGL";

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
        for entry in &self.entries {
            w.string(entry.source_sfi.as_deref());
            w.string(entry.manufacturer.as_deref());
            w.u32(entry.alert_id);
            w.u32(entry.instance);
        }
        w.finish()
    }
}
