use crate::nmea::field::{FieldReader, FieldWriter, NmeaEncodable};

/// One OMEGA line of position.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct OlnPair {
    /// Letter identifiers of the station pair.
    pub stations: Option<String>,
    /// Lane number.
    pub lane: Option<u16>,
    /// Centilane number.
    pub centilane: Option<u16>,
}

/// OLN - OMEGA lines of position.
///
/// Wire layout: NMEA 0183 Sentences Not Recommended for New Designs (2008), p. 8.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Oln {
    /// Three station-pair slots in wire order.
    pub pairs: [OlnPair; 3],
}

impl Oln {
    /// Parse decoded frame fields. Missing or malformed fields become None where applicable.
    pub fn parse(fields: &[&str]) -> Self {
        let mut r = FieldReader::new(fields);
        let pairs = std::array::from_fn(|_| OlnPair {
            stations: r.string(),
            lane: r.u16(),
            centilane: r.u16(),
        });
        Self { pairs }
    }
}

impl NmeaEncodable for Oln {
    const SENTENCE_TYPE: &str = "OLN";

    fn encode(&self) -> Result<Vec<String>, crate::EncodeError> {
        let mut w = FieldWriter::new();
        for entry in &self.pairs {
            w.string(entry.stations.as_deref());
            w.string(entry.lane.map(|value| format!("{value:03}")).as_deref());
            w.string(
                entry
                    .centilane
                    .map(|value| format!("{value:03}"))
                    .as_deref(),
            );
        }
        w.finish()
    }
}
