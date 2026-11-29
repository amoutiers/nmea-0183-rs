use crate::nmea::field::{FieldReader, FieldWriter, NmeaEncodable};

/// DCN - Decca position.
///
/// Wire layout: IEC 61162-1:2007 p. 37.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Dcn {
    /// Decca chain identifier.
    pub chain_id: Option<u8>,
    /// Red zone identifier.
    pub red_zone: Option<String>,
    /// Red line of position.
    pub red_line: Option<f32>,
    /// Red master-line data status.
    pub red_status: Option<char>,
    /// Green zone identifier.
    pub green_zone: Option<String>,
    /// Green line of position.
    pub green_line: Option<f32>,
    /// Green master-line data status.
    pub green_status: Option<char>,
    /// Purple zone identifier.
    pub purple_zone: Option<String>,
    /// Purple line of position.
    pub purple_line: Option<f32>,
    /// Purple master-line data status.
    pub purple_status: Option<char>,
    /// Red line validity for navigation.
    pub red_navigation_use: Option<char>,
    /// Green line validity for navigation.
    pub green_navigation_use: Option<char>,
    /// Purple line validity for navigation.
    pub purple_navigation_use: Option<char>,
    /// Position uncertainty in nautical miles.
    pub position_uncertainty_nm: Option<f32>,
    /// Fix data basis code.
    pub fix_basis: Option<u8>,
}

impl Dcn {
    /// Parse decoded frame fields. Missing or malformed fields become None where applicable.
    pub fn parse(fields: &[&str]) -> Self {
        let mut r = FieldReader::new(fields);
        let chain_id = r.u8();
        let red_zone = r.string();
        let red_line = r.f32();
        let red_status = r.char();
        let green_zone = r.string();
        let green_line = r.f32();
        let green_status = r.char();
        let purple_zone = r.string();
        let purple_line = r.f32();
        let purple_status = r.char();
        let red_navigation_use = r.char();
        let green_navigation_use = r.char();
        let purple_navigation_use = r.char();
        let position_uncertainty_nm = r.f32();
        r.skip();
        let fix_basis = r.u8();
        Self {
            chain_id,
            red_zone,
            red_line,
            red_status,
            green_zone,
            green_line,
            green_status,
            purple_zone,
            purple_line,
            purple_status,
            red_navigation_use,
            green_navigation_use,
            purple_navigation_use,
            position_uncertainty_nm,
            fix_basis,
        }
    }
}

impl NmeaEncodable for Dcn {
    const SENTENCE_TYPE: &str = "DCN";

    fn encode(&self) -> Result<Vec<String>, crate::EncodeError> {
        let mut w = FieldWriter::new();
        w.string(self.chain_id.map(|value| format!("{value:02}")).as_deref());
        w.string(self.red_zone.as_deref());
        w.f32(self.red_line);
        w.char(self.red_status);
        w.string(self.green_zone.as_deref());
        w.f32(self.green_line);
        w.char(self.green_status);
        w.string(self.purple_zone.as_deref());
        w.f32(self.purple_line);
        w.char(self.purple_status);
        w.char(self.red_navigation_use);
        w.char(self.green_navigation_use);
        w.char(self.purple_navigation_use);
        w.f32(self.position_uncertainty_nm);
        w.fixed('N');
        w.u8(self.fix_basis);
        w.finish()
    }
}
