use crate::nmea::field::{FieldReader, FieldWriter, NmeaEncodable};

/// RRT - Report or query an ECDIS route transfer.
///
/// Wire layout: IEC 61162-1:2024 §8.3.85.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Rrt {
    /// Monitored route (M), alternate route (A), or query (Q).
    pub transfer_type: Option<char>,
    /// Name of the transferred route.
    pub route_name: Option<String>,
    /// Version of the route.
    pub route_version: Option<String>,
    /// Current waypoint of a monitored route.
    pub current_waypoint_id: Option<String>,
    /// Whether the receiving device received the route file successfully.
    pub file_transfer_status: Option<char>,
    /// Whether the receiving application accepted the route.
    pub application_status: Option<char>,
}

impl Rrt {
    /// Parse decoded frame fields. Missing or malformed fields become None where applicable.
    pub fn parse(fields: &[&str]) -> Self {
        let mut r = FieldReader::new(fields);
        Self {
            transfer_type: r.char(),
            route_name: r.string(),
            route_version: r.string(),
            current_waypoint_id: r.string(),
            file_transfer_status: r.char(),
            application_status: r.char(),
        }
    }
}

impl NmeaEncodable for Rrt {
    const SENTENCE_TYPE: &str = "RRT";

    fn encode(&self) -> Result<Vec<String>, crate::EncodeError> {
        let mut w = FieldWriter::new();
        w.char(self.transfer_type);
        w.string(self.route_name.as_deref());
        w.string(self.route_version.as_deref());
        w.string(self.current_waypoint_id.as_deref());
        w.char(self.file_transfer_status);
        w.char(self.application_status);
        w.finish()
    }
}
