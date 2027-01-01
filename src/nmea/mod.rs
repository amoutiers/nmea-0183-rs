//! NMEA 0183 sentence parsing and encoding.

mod field;
pub mod sentences;

pub use field::{NmeaEncodable, ddmm_to_decimal, decimal_to_ddmm};
pub use sentences::*;

use crate::{NmeaFrame, NmeaFrameRef};

#[inline]
const fn tag3(code: &str) -> u32 {
    let b = code.as_bytes();
    u32::from_le_bytes([b[0], b[1], b[2], 0])
}

macro_rules! nmea_sentences {
    (
        standard: [ $( [$feat:literal, $variant:ident, $wire:literal] ),* $(,)? ],
        proprietary: [ $( [$pfeat:literal, $pvariant:ident, $pwire:literal] ),* $(,)? ]
    ) => {
        /// Unified enum covering all supported NMEA 0183 sentence types.
        ///
        /// Use `NmeaSentence::parse(&frame)` to dispatch a parsed frame to the
        /// appropriate typed struct. Unknown sentence types are captured in the
        /// `Unknown` variant.
        ///
        /// Proprietary sentences (`$P...`) are dispatched separately from standard
        /// sentences, so there is no risk of collision between e.g. `$PSKPDPT` and
        /// standard `$IIDPT`.
        #[non_exhaustive]
        #[derive(Debug, Clone, PartialEq)]
        pub enum NmeaSentence {
            $(
                #[cfg(feature = $feat)]
                $variant(sentences::$variant),
            )*
            $(
                #[cfg(feature = $pfeat)]
                $pvariant(sentences::$pvariant),
            )*
            Unknown {
                prefix: char,
                talker: String,
                sentence_type: String,
                fields: Vec<String>,
                tag_block: Option<String>,
            },
        }

        impl NmeaSentence {
            /// Parse a frame into a typed sentence variant.
            ///
            /// Standard sentences are dispatched on `frame.sentence_type` (3-char code).
            /// Proprietary sentences (where `frame.talker` is empty) are dispatched on
            /// the full address in `frame.sentence_type` (e.g. `"PASHR"`, `"PSKPDPT"`).
            ///
            /// Returns `Unknown` for unrecognized types.
            pub fn parse(frame: &NmeaFrame<'_>) -> Self {
                Self::parse_ref(frame.as_ref())
            }

            /// Parse a borrowed [`NmeaFrameRef`] (e.g. from [`crate::parse_frame_into`])
            /// into a typed sentence variant.
            pub fn parse_ref(frame: NmeaFrameRef<'_, '_>) -> Self {
                if frame.prefix != '$' {
                    #[cfg(feature = "ttd")]
                    if frame.prefix == '!' && frame.sentence_type == "TTD" {
                        return Self::Ttd(sentences::Ttd::parse(frame.fields));
                    }
                    return Self::from_frame_ref(frame);
                }

                // Standard table matches the 3-char code for '$'-prefixed frames
                // using a packed u32 key for fast integer dispatch.
                if let [b0, b1, b2] = *frame.sentence_type.as_bytes() {
                    #[allow(non_upper_case_globals)]
                    mod tags {
                        use super::tag3;
                        $(
                            #[cfg(feature = $feat)]
                            pub const $variant: u32 = tag3($wire);
                        )*
                    }
                    let key = u32::from_le_bytes([b0, b1, b2, 0]);
                    match key {
                        $(
                            #[cfg(feature = $feat)]
                            tags::$variant => return Self::$variant(sentences::$variant::parse(frame.fields)),
                        )*
                        _ => {}
                    }
                }

                // Proprietary table — full address in `sentence_type`, only for
                // proprietary frames (talker is empty per the frame parser).
                if frame.talker.is_empty() {
                    // Ashtech receivers also send `$PASHR,POS,…`, `$PASHR,ATT,…` and others:
                    // only the variant that starts with a time is the attitude sentence.
                    #[cfg(feature = "pashr")]
                    if frame.sentence_type == "PASHR"
                        && frame
                            .fields
                            .first()
                            .is_some_and(|f| f.starts_with(|c: char| c.is_ascii_alphabetic()))
                    {
                        return Self::from_frame_ref(frame);
                    }
                    match frame.sentence_type {
                        $(
                            #[cfg(feature = $pfeat)]
                            $pwire => return Self::$pvariant(sentences::$pvariant::parse(frame.fields)),
                        )*
                        _ => {}
                    }
                }

                Self::from_frame_ref(frame)
            }

            /// Encode a typed variant with the given talker.
            ///
            /// Proprietary variants ignore the talker.
            /// `Unknown` preserves its captured envelope and ignores the given talker.
            /// Typed variants do not retain tags: keep the original [`NmeaFrame`]
            /// to re-emit their full envelope.
            pub fn to_sentence(&self, talker: &str) -> Result<String, crate::EncodeError> {
                let mut out = String::with_capacity(82);
                self.to_sentence_into(talker, &mut out)?;
                Ok(out)
            }

            /// Encode a typed variant into a caller-provided `String` buffer.
            pub fn to_sentence_into(
                &self,
                talker: &str,
                out: &mut String,
            ) -> Result<(), crate::EncodeError> {
                match self {
                    $(
                        #[cfg(feature = $feat)]
                        Self::$variant(value) => NmeaEncodable::to_sentence_into(value, talker, out),
                    )*
                    $(
                        #[cfg(feature = $pfeat)]
                        Self::$pvariant(value) => NmeaEncodable::to_sentence_into(value, talker, out),
                    )*
                    Self::Unknown { prefix, talker, sentence_type, fields, tag_block } => {
                        let refs: Vec<&str> = fields.iter().map(String::as_str).collect();
                        NmeaFrameRef {
                            prefix: *prefix,
                            talker,
                            sentence_type,
                            fields: &refs,
                            tag_block: tag_block.as_deref(),
                        }.to_sentence_into(out)
                    },
                }
            }

            /// Encode a typed variant and validate its strict frame envelope.
            /// This does not validate every field's semantics.
            pub fn to_sentence_strict(&self, talker: &str) -> Result<String, crate::StrictEncodeError> {
                let mut out = String::with_capacity(82);
                self.to_sentence_strict_into(talker, &mut out)?;
                Ok(out)
            }

            /// Encode a typed variant into `out` and validate its strict frame envelope.
            pub fn to_sentence_strict_into(
                &self,
                talker: &str,
                out: &mut String,
            ) -> Result<(), crate::StrictEncodeError> {
                self.to_sentence_into(talker, out)?;
                crate::validate_sentence(out)?;
                Ok(())
            }

            /// Build an owned `Unknown` variant preserving the frame's envelope and fields.
            fn from_frame_ref(frame: NmeaFrameRef<'_, '_>) -> Self {
                Self::Unknown {
                    prefix: frame.prefix,
                    talker: frame.talker.to_string(),
                    sentence_type: frame.sentence_type.to_string(),
                    fields: frame.fields.iter().map(|f| (*f).to_string()).collect(),
                    tag_block: frame.tag_block.map(str::to_owned),
                }
            }
        }

        #[cfg(test)]
        #[test]
        fn sentence_defaults_construct() {
            $(
                #[cfg(feature = $feat)]
                {
                    let _: sentences::$variant = sentences::$variant::parse(&[]);
                    let _ = sentences::$variant::default();
                }
            )*
            $(
                #[cfg(feature = $pfeat)]
                {
                    let _: sentences::$pvariant = sentences::$pvariant::parse(&[]);
                    let _ = sentences::$pvariant::default();
                }
            )*
        }
    };
}

nmea_sentences![
    standard: [
        // Position
        ["dcn", Dcn, "DCN"],
        ["dtm", Dtm, "DTM"],
        ["glc", Glc, "GLC"],
        ["gmp", Gmp, "GMP"],
        ["gxa", Gxa, "GXA"],
        ["rma", Rma, "RMA"],
        ["rmc", Rmc, "RMC"],
        // Satellites
        ["alm", Alm, "ALM"],
        ["gbs", Gbs, "GBS"],
        ["gdc", Gdc, "GDC"],
        ["gfa", Gfa, "GFA"],
        ["grs", Grs, "GRS"],
        ["gsa", Gsa, "GSA"],
        ["gsv", Gsv, "GSV"],
        ["gst", Gst, "GST"],
        ["gga", Gga, "GGA"],
        ["gll", Gll, "GLL"],
        ["gns", Gns, "GNS"],
        ["mla", Mla, "MLA"],
        // Wind
        ["mwd", Mwd, "MWD"],
        ["mwv", Mwv, "MWV"],
        ["vpw", Vpw, "VPW"],
        ["vwr", Vwr, "VWR"],
        ["vwt", Vwt, "VWT"],
        // AIS interface
        ["abk", Abk, "ABK"],
        ["aca", Aca, "ACA"],
        ["acs", Acs, "ACS"],
        ["air", Air, "AIR"],
        ["lr1", Lr1, "LR1"],
        ["lr2", Lr2, "LR2"],
        ["lr3", Lr3, "LR3"],
        ["lrf", Lrf, "LRF"],
        ["lri", Lri, "LRI"],
        ["ssd", Ssd, "SSD"],
        ["trl", Trl, "TRL"],
        ["vsd", Vsd, "VSD"],
        // Heading
        ["hcr", Hcr, "HCR"],
        ["hdt", Hdt, "HDT"],
        ["hmr", Hmr, "HMR"],
        ["hms", Hms, "HMS"],
        ["hdg", Hdg, "HDG"],
        ["hdm", Hdm, "HDM"],
        ["hrm", Hrm, "HRM"],
        ["hsc", Hsc, "HSC"],
        ["rot", Rot, "ROT"],
        ["ths", Ths, "THS"],
        ["trd", Trd, "TRD"],
        // Navigation
        ["aam", Aam, "AAM"],
        ["osd", Osd, "OSD"],
        ["apb", Apb, "APB"],
        ["bec", Bec, "BEC"],
        ["bod", Bod, "BOD"],
        ["bwc", Bwc, "BWC"],
        ["bwr", Bwr, "BWR"],
        ["bww", Bww, "BWW"],
        ["rmb", Rmb, "RMB"],
        ["rte", Rte, "RTE"],
        ["wcv", Wcv, "WCV"],
        ["wnc", Wnc, "WNC"],
        ["wpl", Wpl, "WPL"],
        ["xte", Xte, "XTE"],
        ["xtr", Xtr, "XTR"],
        ["zdl", Zdl, "ZDL"],
        ["zfo", Zfo, "ZFO"],
        ["ztg", Ztg, "ZTG"],
        // Steering and propulsion
        ["epm", Epm, "EPM"],
        ["epv", Epv, "EPV"],
        ["etl", Etl, "ETL"],
        ["htc", Htc, "HTC"],
        ["htd", Htd, "HTD"],
        ["prc", Prc, "PRC"],
        ["ror", Ror, "ROR"],
        ["rsa", Rsa, "RSA"],
        ["trc", Trc, "TRC"],
        // Speed
        ["vbw", Vbw, "VBW"],
        ["vlw", Vlw, "VLW"],
        ["vtg", Vtg, "VTG"],
        ["vhw", Vhw, "VHW"],
        ["rpm", Rpm, "RPM"],
        ["vdr", Vdr, "VDR"],
        // Depth
        ["dpt", Dpt, "DPT"],
        ["dbt", Dbt, "DBT"],
        ["dbs", Dbs, "DBS"],
        ["dbk", Dbk, "DBK"],
        // Environment
        ["cur", Cur, "CUR"],
        ["mda", Mda, "MDA"],
        ["mta", Mta, "MTA"],
        ["mtw", Mtw, "MTW"],
        ["xdr", Xdr, "XDR"],
        // Radar / Target tracking
        ["rsd", Rsd, "RSD"],
        ["tll", Tll, "TLL"],
        ["tlb", Tlb, "TLB"],
        ["ttd", Ttd, "TTD"],
        ["ttm", Ttm, "TTM"],
        // Alert
        ["ack", Ack, "ACK"],
        ["acn", Acn, "ACN"],
        ["agl", Agl, "AGL"],
        ["akd", Akd, "AKD"],
        ["ala", Ala, "ALA"],
        ["alc", Alc, "ALC"],
        ["alf", Alf, "ALF"],
        ["alr", Alr, "ALR"],
        ["arc", Arc, "ARC"],
        ["dor", Dor, "DOR"],
        ["eve", Eve, "EVE"],
        ["fir", Fir, "FIR"],
        ["nak", Nak, "NAK"],
        ["sm1", Sm1, "SM1"],
        ["sm2", Sm2, "SM2"],
        ["sm3", Sm3, "SM3"],
        ["sm4", Sm4, "SM4"],
        ["smb", Smb, "SMB"],
        ["smv", Smv, "SMV"],
        // Vessel systems
        ["ddc", Ddc, "DDC"],
        ["gen", Gen, "GEN"],
        ["hss", Hss, "HSS"],
        ["stn", Stn, "STN"],
        // Communication
        ["dsc", Dsc, "DSC"],
        ["dse", Dse, "DSE"],
        ["dsi", Dsi, "DSI"],
        ["dsr", Dsr, "DSR"],
        ["fsi", Fsi, "FSI"],
        ["lcd", Lcd, "LCD"],
        ["msk", Msk, "MSK"],
        ["mss", Mss, "MSS"],
        ["nrm", Nrm, "NRM"],
        ["nrx", Nrx, "NRX"],
        ["spw", Spw, "SPW"],
        ["tut", Tut, "TUT"],
        ["txt", Txt, "TXT"],
        ["ver", Ver, "VER"],
        // Heartbeat
        ["hbt", Hbt, "HBT"],
        // Time
        ["zda", Zda, "ZDA"],
    ],
    proprietary: [
        // Proprietary — Ashtech/Trimble
        ["pashr", Pashr, "PASHR"],
        ["pcdin", Pcdin, "PCDIN"],
        // Proprietary — Garmin
        ["pgrme", Pgrme, "PGRME"],
        ["pgrmt", Pgrmt, "PGRMT"],
        ["phtro", Phtro, "PHTRO"],
        ["prdid", Prdid, "PRDID"],
        // Proprietary — Skipper
        ["pklid", Pklid, "PKLID"],
        ["pklds", Pklds, "PKLDS"],
        ["pklsh", Pklsh, "PKLSH"],
        ["pknds", Pknds, "PKNDS"],
        ["pknid", Pknid, "PKNID"],
        ["pknsh", Pknsh, "PKNSH"],
        ["pkwdwpl", Pkwdwpl, "PKWDWPL"],
        ["pmtk", Pmtk, "PMTK001"],
        ["psoncms", Psoncms, "PSONCMS"],
        ["pskpdpt", Pskpdpt, "PSKPDPT"],
    ]
];

#[cfg(test)]
mod tests {
    #[cfg(any(feature = "pgrme", feature = "pskpdpt", feature = "rmc"))]
    use super::*;
    #[cfg(any(feature = "pgrme", feature = "pskpdpt", feature = "rmc"))]
    use crate::parse_frame;

    #[test]
    #[cfg(feature = "pgrme")]
    fn proprietary_dispatch_requires_empty_talker() {
        let frame = NmeaFrame {
            prefix: '$',
            talker: "GP",
            sentence_type: "PGRME",
            fields: vec!["1", "2", "3"],
            tag_block: None,
        };
        assert!(matches!(
            NmeaSentence::parse(&frame),
            NmeaSentence::Unknown { .. }
        ));
    }

    #[test]
    #[cfg(feature = "rmc")]
    fn talkerless_standard_address_dispatches() {
        // A bare "$RMC,..." (no talker) parses with talker == "".
        let frame = parse_frame("$RMC,175957.917,A,3857.1234,N,07705.1234,W,0.0,0.0,010100,,,A*60")
            .expect("valid frame");
        assert_eq!(frame.talker, "");
        assert_eq!(frame.sentence_type, "RMC");
        // It must dispatch to the standard Rmc variant, not Unknown.
        assert!(matches!(NmeaSentence::parse(&frame), NmeaSentence::Rmc(_)));
    }

    #[test]
    #[cfg(feature = "pskpdpt")]
    fn proprietary_still_dispatches() {
        let frame = parse_frame("$PSKPDPT,0002.5,+00.0,0010,10,03,*77").expect("valid");
        assert!(matches!(
            NmeaSentence::parse(&frame),
            NmeaSentence::Pskpdpt(_)
        ));
    }

    #[test]
    #[cfg(feature = "rmc")]
    fn parse_ref_and_to_sentence_into_match_owned() {
        let line = "$GPRMC,085412.000,A,5222.3198,N,00454.5784,E,0.58,251.34,030414,,,A*65\r\n";
        let mut fields = Vec::with_capacity(16);
        let frame_ref = crate::parse_frame_into(line, &mut fields).expect("parse_ref");
        let parsed = NmeaSentence::parse_ref(frame_ref);
        let owned = NmeaSentence::parse(&parse_frame(line).expect("parse"));
        assert_eq!(parsed, owned);

        let mut out = String::with_capacity(82);
        parsed.to_sentence_into("GP", &mut out).expect("encode");
        assert_eq!(out, owned.to_sentence("GP").expect("owned encode"));
    }
}

#[cfg(all(test, not(feature = "rmc")))]
#[test]
fn disabled_sentence_preserves_envelope() {
    let frame = crate::parse_frame("$GPRMC,,").expect("frame");
    let value = NmeaSentence::parse(&frame);
    assert!(matches!(value, NmeaSentence::Unknown { .. }));
    let line = value.to_sentence("ignored").expect("encode");
    assert_eq!(crate::parse_frame(&line).expect("reparse"), frame);
}
