#![cfg_attr(
    not(test),
    deny(
        clippy::panic,
        clippy::expect_used,
        clippy::todo,
        clippy::unimplemented,
        clippy::unreachable
    )
)]
//! # nmea-0183-rs
//!
//! Bidirectional NMEA 0183 parser/encoder with AIS decoding and transponder-message encoding.
//!
//! ## Architecture
//!
//! ```text
//! raw line ──→ parse_frame() ──→ NmeaFrame { prefix, talker, sentence_type, fields }
//!                                     │
//!                      ┌──────────────┼──────────────┐
//!                      ▼              ▼               ▼
//!                $ + known      $ + unknown     ! AIVDM/AIVDO     AIS app sentences
//!                      │              │               │              │
//!                      ▼              ▼               ▼              ▼
//!               Typed struct    Raw fields      AisMessage enum   AIS sentence struct
//! ```
//!
//! ## Public API
//!
//! - [`parse_frame`] / [`encode_frame`] — device-compatible frame APIs (always available)
//! - [`parse_frame_strict`] / [`validate_sentence`] / [`encode_frame_strict`] — strict frame-envelope APIs (always available)
//! - `NmeaSentence` — dispatch enum for all typed NMEA sentences (requires an NMEA feature)
//! - `NmeaEncodable` — trait providing compatible and strict wire encoding (requires an NMEA feature)
//! - `ais` provides VDM/VDO decoding and transponder-message encoding with the `ais` feature.
//! - `ais::sentences` exposes ABM and BBM through their respective `abm` and `bbm` features, both included in `ais`.
//!
//! `NmeaFrame::to_sentence()` re-encodes envelope data, including tag blocks,
//! while normalizing checksums and CRLF. Keep the original line for exact bytes.
//! `NmeaSentence` and `ais::sentences::AisSentence` also expose compatible and
//! strict encoding; their `Unknown` variants own and preserve the captured envelope.
//! Typed variants require the original frame to retain tags and the original talker.
//! NMEA and ABM/BBM structs implement `Default` for construction with partial data.
//! Their field parsers return `Self` directly; missing or malformed fields remain optional.
//!
//! With `ais`, `AisParser::decode()` distinguishes ignored frames,
//! pending fragments, messages and `AisDecodeError` through a `Result`.
//! Use one parser per physical source.
//! Position timestamps use `ais::messages::PositionTimestamp`, preserving the
//! unavailable, manual-input, dead-reckoning and inoperative states.
//!
//! ## Partial construction and enum encoding
//!
//! ```
//! # #[cfg(feature = "dpt")]
//! # {
//! use nmea_0183_rs::{NmeaSentence, parse_frame};
//! use nmea_0183_rs::nmea::Dpt;
//! let value = NmeaSentence::Dpt(Dpt { depth: Some(4.1), ..Default::default() });
//! let output = value.to_sentence_strict("SD")?;
//! assert_eq!(NmeaSentence::parse(&parse_frame(&output)?), value);
//! # }
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
//!
//! Strict validation covers the shared frame envelope. It does not validate every
//! formatter's field semantics, serial transport settings, transmission timing,
//! or multipart reassembly outside the AIS parser.
//!
//! ## Features
//!
//! - `nmea` (default): all 129 standard NMEA sentence types
//! - `nmea_proprietary` (default) — all 16 proprietary NMEA sentence types
//! - `ais` (default) — decoding for all numeric AIS Types 1-27, encoder support for Types 1/2/3, 4, 5, 9, 11, 12, 14, 18, 19, 21, 24 and 27, plus ABK, ABM, ACA, ACS, AIR, BBM, LR1, LR2, LR3, LRF, LRI, SSD, TRL and VSD sentences
//! - Release 0.9.5 adds STN, XTR, ZDL, and ZFO: 101 NMEA formatters
//!   (85 standard, 16 proprietary) and 1076 passing all-features tests,
//!   including doctests
//! - Release 0.9.6 adds ALM, FSI, MSK, and MSS: 105 NMEA formatters
//!   (89 standard, 16 proprietary) and 1113 passing all-features tests,
//!   including doctests
//! - Release 0.9.7 adds HRM, NAK, ROR, and SPW, bringing coverage to
//!   109 NMEA formatters (93 standard, 16 proprietary) and 1242 passing
//!   all-features tests, including doctests
//! - Release 0.9.8 adds HTC, HTD, PRC, and TRC through `steering`,
//!   bringing coverage to 113 NMEA formatters (97 standard, 16 proprietary)
//!   and 1266 passing all-features tests, including doctests
//! - Release 0.9.9 adds ABK, ACS, AIR, and SSD through `nmea` and `ais`,
//!   bringing coverage to 117 NMEA formatters (101 standard, 16 proprietary)
//!   and 1290 passing all-features tests, including doctests
//! - Release 0.9.10 adds ACA, AGL, AKD, and CUR, bringing coverage to 121 NMEA
//!   formatters (105 standard, 16 proprietary) and 1316 passing all-features
//!   tests, including doctests
//! - Release 0.9.11 adds DCN, DDC, EPM, and EPV, bringing coverage to 125 NMEA
//!   formatters (109 standard, 16 proprietary) and 1343 passing all-features
//!   tests, including doctests
//! - Release 0.9.12 adds ETL, GDC, GEN, and GLC, bringing coverage to 129 NMEA
//!   formatters (113 standard, 16 proprietary) and 1373 passing all-features
//!   tests, including doctests
//! - Release 0.9.13 adds LR1, LR2, LRF, and LRI, bringing coverage to 133 NMEA
//!   formatters (117 standard, 16 proprietary) and 1403 passing all-features
//!   tests, including doctests
//! - Release 0.9.14 adds GXA, HCR, HSS, and LCD, bringing coverage to 137 NMEA
//!   formatters (121 standard, 16 proprietary) and 1430 passing all-features
//!   tests, including doctests
//! - Release 0.9.15 adds LR3, MLA, TRL, and TUT, bringing coverage to 141 NMEA
//!   formatters (125 standard, 16 proprietary) and 1460 passing all-features
//!   tests, including doctests
//! - Unreleased support adds NRM, NRX, SMB, and SMV, for 145 NMEA formatters
//!   (129 standard, 16 proprietary) and 1491 passing all-features tests, including
//!   doctests
//! - `dbs`, `dbt`, `dpt`, … — individual sentence types

mod compliance;
mod error;
mod frame;

// Single source of truth for the "any NMEA sentence feature is active" predicate.
// Add new sentence feature names here when wiring a new type.
macro_rules! nmea_item {
    ($item:item) => {
        #[cfg(any(
            feature = "nmea",
            feature = "aam",
            feature = "abk",
            feature = "aca",
            feature = "ack",
            feature = "acn",
            feature = "acs",
            feature = "agl",
            feature = "air",
            feature = "akd",
            feature = "ala",
            feature = "alc",
            feature = "alf",
            feature = "alm",
            feature = "alr",
            feature = "arc",
            feature = "apb",
            feature = "bec",
            feature = "bod",
            feature = "bwc",
            feature = "bwr",
            feature = "bww",
            feature = "cur",
            feature = "dbk",
            feature = "dbs",
            feature = "dbt",
            feature = "dcn",
            feature = "ddc",
            feature = "dor",
            feature = "dpt",
            feature = "dsc",
            feature = "dse",
            feature = "dsi",
            feature = "dsr",
            feature = "dtm",
            feature = "epm",
            feature = "epv",
            feature = "etl",
            feature = "eve",
            feature = "fir",
            feature = "fsi",
            feature = "gbs",
            feature = "gdc",
            feature = "gen",
            feature = "gfa",
            feature = "gga",
            feature = "glc",
            feature = "gll",
            feature = "gmp",
            feature = "gns",
            feature = "grs",
            feature = "gsa",
            feature = "gsv",
            feature = "gst",
            feature = "gxa",
            feature = "hbt",
            feature = "hcr",
            feature = "hdg",
            feature = "hdm",
            feature = "hdt",
            feature = "hmr",
            feature = "hms",
            feature = "hrm",
            feature = "hsc",
            feature = "hss",
            feature = "htc",
            feature = "htd",
            feature = "lcd",
            feature = "lr1",
            feature = "lr2",
            feature = "lr3",
            feature = "lrf",
            feature = "lri",
            feature = "mda",
            feature = "mla",
            feature = "msk",
            feature = "mss",
            feature = "mta",
            feature = "mtw",
            feature = "mwd",
            feature = "mwv",
            feature = "nak",
            feature = "nrm",
            feature = "nrx",
            feature = "osd",
            feature = "pashr",
            feature = "pcdin",
            feature = "pgrme",
            feature = "pgrmt",
            feature = "phtro",
            feature = "pklid",
            feature = "pklds",
            feature = "pklsh",
            feature = "pknds",
            feature = "pknid",
            feature = "pknsh",
            feature = "pkwdwpl",
            feature = "pmtk",
            feature = "prc",
            feature = "prdid",
            feature = "psoncms",
            feature = "pskpdpt",
            feature = "rma",
            feature = "rmb",
            feature = "rmc",
            feature = "ror",
            feature = "rot",
            feature = "rpm",
            feature = "rsa",
            feature = "rsd",
            feature = "rte",
            feature = "smb",
            feature = "smv",
            feature = "spw",
            feature = "ssd",
            feature = "stn",
            feature = "ths",
            feature = "trc",
            feature = "trd",
            feature = "trl",
            feature = "tll",
            feature = "tlb",
            feature = "ttd",
            feature = "ttm",
            feature = "tut",
            feature = "txt",
            feature = "vbw",
            feature = "vdr",
            feature = "ver",
            feature = "vhw",
            feature = "vlw",
            feature = "vpw",
            feature = "vtg",
            feature = "vwr",
            feature = "vwt",
            feature = "vsd",
            feature = "wcv",
            feature = "wnc",
            feature = "wpl",
            feature = "xdr",
            feature = "xte",
            feature = "xtr",
            feature = "zda",
            feature = "zdl",
            feature = "zfo",
            feature = "ztg",
        ))]
        $item
    };
}

nmea_item! { pub mod nmea; }

#[cfg(any(feature = "ais", feature = "abm", feature = "bbm"))]
pub mod ais;

pub use compliance::*;
pub use error::*;
pub use frame::*;

nmea_item! { pub use nmea::NmeaSentence; }
nmea_item! { pub use nmea::NmeaEncodable; }

#[cfg(all(test, any(feature = "mwd", feature = "xdr")))]
mod test_support {
    include!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/support/bounded.rs"
    ));
}
