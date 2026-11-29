use crate::nmea::field::{FieldReader, FieldWriter, NmeaEncodable};

/// One navigation data source selection.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct SelSelection {
    /// Data type such as POS, SOG, STW, DEP, HEA, or TIM.
    pub data_id: Option<String>,
    /// System Function ID of the selected sensor.
    pub sensor_sfi: Option<String>,
}

/// SEL - Selection of navigation data sources.
///
/// Wire layout: IEC 61162-1:2024 §8.3.89.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Sel {
    /// Selected navigation data sources in wire order.
    pub selections: Vec<SelSelection>,
}

impl Sel {
    /// Parse decoded frame fields. Missing or malformed fields become None where applicable.
    pub fn parse(fields: &[&str]) -> Self {
        let selections = fields
            .chunks(2)
            .map(|entry| {
                let mut r = FieldReader::new(entry);
                SelSelection {
                    data_id: r.string(),
                    sensor_sfi: r.string(),
                }
            })
            .collect();
        Self { selections }
    }
}

impl NmeaEncodable for Sel {
    const SENTENCE_TYPE: &str = "SEL";

    fn encode(&self) -> Result<Vec<String>, crate::EncodeError> {
        let mut w = FieldWriter::new();
        for entry in &self.selections {
            w.string(entry.data_id.as_deref());
            w.string(entry.sensor_sfi.as_deref());
        }
        w.finish()
    }
}
