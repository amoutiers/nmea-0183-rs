//! NMEA 0183 sentence parsing and encoding.

mod field;
pub mod sentences;

pub use field::{NmeaEncodable, ddmm_to_decimal, decimal_to_ddmm};
pub use sentences::*;

use crate::NmeaFrame;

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
                if frame.prefix != '$' {
                    #[cfg(feature = "ttd")]
                    if frame.prefix == '!' && frame.talker == "**" && frame.sentence_type == "TTD" {
                        return Self::Ttd(sentences::Ttd::parse(&frame.fields));
                    }
                    return Self::from_frame(frame);
                }

                // Standard table matches the 3-char code for '$'-prefixed frames.
                // Proprietary wire codes (PASHR, PSKPDPT, …) never collide with a
                // 3-char standard code, so a proprietary frame falls through.
                match frame.sentence_type {
                    $(
                        #[cfg(feature = $feat)]
                        $wire => return Self::$variant(sentences::$variant::parse(&frame.fields)),
                    )*
                    _ => {}
                }

                // Proprietary table — full address in `sentence_type`, only for
                // proprietary frames (talker is empty per the frame parser).
                if frame.talker.is_empty() {
                    match frame.sentence_type {
                        $(
                            #[cfg(feature = $pfeat)]
                            $pwire => return Self::$pvariant(sentences::$pvariant::parse(&frame.fields)),
                        )*
                        _ => {}
                    }
                }

                Self::from_frame(frame)
            }

            /// Encode a typed variant with the given talker.
            ///
            /// Proprietary variants ignore the talker; TTD requires `"**"`.
            /// `Unknown` preserves its captured envelope and ignores the given talker.
            /// Typed variants do not retain tags: keep the original [`NmeaFrame`]
            /// to re-emit their full envelope.
            pub fn to_sentence(&self, talker: &str) -> Result<String, crate::EncodeError> {
                match self {
                    $(
                        #[cfg(feature = $feat)]
                        Self::$variant(value) => NmeaEncodable::to_sentence(value, talker),
                    )*
                    $(
                        #[cfg(feature = $pfeat)]
                        Self::$pvariant(value) => NmeaEncodable::to_sentence(value, talker),
                    )*
                    Self::Unknown { prefix, talker, sentence_type, fields, tag_block } => {
                        NmeaFrame {
                            prefix: *prefix,
                            talker,
                            sentence_type,
                            fields: fields.iter().map(String::as_str).collect(),
                            tag_block: tag_block.as_deref(),
                        }.to_sentence()
                    },
                }
            }

            /// Encode a typed variant and validate its strict frame envelope.
            /// This does not validate every field's semantics.
            pub fn to_sentence_strict(&self, talker: &str) -> Result<String, crate::StrictEncodeError> {
                let sentence = self.to_sentence(talker)?;
                crate::validate_sentence(&sentence)?;
                Ok(sentence)
            }

            /// Build an owned `Unknown` variant preserving the frame's envelope and fields.
            fn from_frame(frame: &NmeaFrame<'_>) -> Self {
                Self::Unknown {
                    prefix: frame.prefix,
                    talker: frame.talker.to_string(),
                    sentence_type: frame.sentence_type.to_string(),
                    fields: frame.fields.iter().map(|f| f.to_string()).collect(),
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
        ["gmp", Gmp, "GMP"],
        ["rma", Rma, "RMA"],
        ["rmc", Rmc, "RMC"],
        // Satellites
        ["alm", Alm, "ALM"],
        ["gbs", Gbs, "GBS"],
        ["gfa", Gfa, "GFA"],
        ["grs", Grs, "GRS"],
        ["gsa", Gsa, "GSA"],
        ["gsv", Gsv, "GSV"],
        ["gst", Gst, "GST"],
        ["gga", Gga, "GGA"],
        ["gll", Gll, "GLL"],
        ["gns", Gns, "GNS"],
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
        ["ssd", Ssd, "SSD"],
        ["vsd", Vsd, "VSD"],
        // Heading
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
        // Vessel systems
        ["ddc", Ddc, "DDC"],
        ["stn", Stn, "STN"],
        // Communication
        ["dsc", Dsc, "DSC"],
        ["dse", Dse, "DSE"],
        ["dsi", Dsi, "DSI"],
        ["dsr", Dsr, "DSR"],
        ["fsi", Fsi, "FSI"],
        ["msk", Msk, "MSK"],
        ["mss", Mss, "MSS"],
        ["spw", Spw, "SPW"],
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
