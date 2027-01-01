//! NMEA 0183 sentence type definitions.

#[cfg(feature = "aam")]
mod aam;
#[cfg(feature = "abk")]
mod abk;
#[cfg(feature = "aca")]
mod aca;
#[cfg(feature = "ack")]
mod ack;
#[cfg(feature = "acn")]
mod acn;
#[cfg(feature = "acs")]
mod acs;
#[cfg(feature = "agl")]
mod agl;
#[cfg(feature = "air")]
mod air;
#[cfg(feature = "akd")]
mod akd;
#[cfg(feature = "ala")]
mod ala;
#[cfg(feature = "alc")]
mod alc;
#[cfg(feature = "alf")]
mod alf;
#[cfg(feature = "alm")]
mod alm;
#[cfg(feature = "alr")]
mod alr;
#[cfg(feature = "arc")]
mod arc;
#[cfg(feature = "apb")]
mod apb;
#[cfg(feature = "bec")]
mod bec;
#[cfg(feature = "bod")]
mod bod;
#[cfg(feature = "bwc")]
mod bwc;
#[cfg(feature = "bwr")]
mod bwr;
#[cfg(feature = "bww")]
mod bww;
#[cfg(feature = "cur")]
mod cur;
#[cfg(feature = "dbk")]
mod dbk;
#[cfg(feature = "dbs")]
mod dbs;
#[cfg(feature = "dbt")]
mod dbt;
#[cfg(feature = "dcn")]
mod dcn;
#[cfg(feature = "ddc")]
mod ddc;
#[cfg(feature = "dor")]
mod dor;
#[cfg(feature = "dpt")]
mod dpt;
#[cfg(feature = "dsc")]
mod dsc;
#[cfg(feature = "dse")]
mod dse;
#[cfg(feature = "dsi")]
mod dsi;
#[cfg(feature = "dsr")]
mod dsr;
#[cfg(feature = "dtm")]
mod dtm;
#[cfg(feature = "epm")]
mod epm;
#[cfg(feature = "epv")]
mod epv;
#[cfg(feature = "etl")]
mod etl;
#[cfg(feature = "eve")]
mod eve;
#[cfg(feature = "fir")]
mod fir;
#[cfg(feature = "fsi")]
mod fsi;
#[cfg(feature = "gbs")]
mod gbs;
#[cfg(feature = "gdc")]
mod gdc;
#[cfg(feature = "gen")]
mod r#gen;
#[cfg(feature = "gfa")]
mod gfa;
#[cfg(feature = "gga")]
mod gga;
#[cfg(feature = "glc")]
mod glc;
#[cfg(feature = "gll")]
mod gll;
#[cfg(feature = "gmp")]
mod gmp;
#[cfg(feature = "gns")]
mod gns;
#[cfg(feature = "grs")]
mod grs;
#[cfg(feature = "gsa")]
mod gsa;
#[cfg(feature = "gst")]
mod gst;
#[cfg(feature = "gsv")]
mod gsv;
#[cfg(feature = "gxa")]
mod gxa;
#[cfg(feature = "hbt")]
mod hbt;
#[cfg(feature = "hcr")]
mod hcr;
#[cfg(feature = "hdg")]
mod hdg;
#[cfg(feature = "hdm")]
mod hdm;
#[cfg(feature = "hdt")]
mod hdt;
#[cfg(feature = "hmr")]
mod hmr;
#[cfg(feature = "hms")]
mod hms;
#[cfg(feature = "hrm")]
mod hrm;
#[cfg(feature = "hsc")]
mod hsc;
#[cfg(feature = "hss")]
mod hss;
#[cfg(feature = "htc")]
mod htc;
#[cfg(feature = "htd")]
mod htd;
#[cfg(feature = "lcd")]
mod lcd;
#[cfg(feature = "lr1")]
mod lr1;
#[cfg(feature = "lr2")]
mod lr2;
#[cfg(feature = "lr3")]
mod lr3;
#[cfg(feature = "lrf")]
mod lrf;
#[cfg(feature = "lri")]
mod lri;
#[cfg(feature = "mda")]
mod mda;
#[cfg(feature = "mla")]
mod mla;
#[cfg(feature = "msk")]
mod msk;
#[cfg(feature = "mss")]
mod mss;
#[cfg(feature = "mta")]
mod mta;
#[cfg(feature = "mtw")]
mod mtw;
#[cfg(feature = "mwd")]
mod mwd;
#[cfg(feature = "mwv")]
mod mwv;
#[cfg(feature = "nrm")]
mod nrm;
#[cfg(feature = "nrx")]
mod nrx;
#[cfg(feature = "nak")]
mod nak;
#[cfg(feature = "osd")]
mod osd;
#[cfg(feature = "pashr")]
mod pashr;
#[cfg(feature = "pcdin")]
mod pcdin;
#[cfg(feature = "pgrme")]
mod pgrme;
#[cfg(feature = "pgrmt")]
mod pgrmt;
#[cfg(feature = "phtro")]
mod phtro;
#[cfg(feature = "pklid")]
mod pklid;
#[cfg(feature = "pklds")]
mod pklds;
#[cfg(feature = "pklsh")]
mod pklsh;
#[cfg(feature = "pknds")]
mod pknds;
#[cfg(feature = "pknid")]
mod pknid;
#[cfg(feature = "pknsh")]
mod pknsh;
#[cfg(feature = "pkwdwpl")]
mod pkwdwpl;
#[cfg(feature = "pmtk")]
mod pmtk;
#[cfg(feature = "prc")]
mod prc;
#[cfg(feature = "prdid")]
mod prdid;
#[cfg(feature = "psoncms")]
mod psoncms;
#[cfg(feature = "pskpdpt")]
mod pskpdpt;
#[cfg(feature = "rmb")]
mod rmb;
#[cfg(feature = "rma")]
mod rma;
#[cfg(feature = "rmc")]
mod rmc;
#[cfg(feature = "rsd")]
mod rsd;
#[cfg(feature = "ror")]
mod ror;
#[cfg(feature = "rot")]
mod rot;
#[cfg(feature = "rpm")]
mod rpm;
#[cfg(feature = "rsa")]
mod rsa;
#[cfg(feature = "rte")]
mod rte;
#[cfg(feature = "sm1")]
mod sm1;
#[cfg(feature = "sm2")]
mod sm2;
#[cfg(feature = "sm3")]
mod sm3;
#[cfg(feature = "sm4")]
mod sm4;
#[cfg(feature = "smb")]
mod smb;
#[cfg(feature = "smv")]
mod smv;
#[cfg(feature = "spw")]
mod spw;
#[cfg(feature = "ssd")]
mod ssd;
#[cfg(feature = "stn")]
mod stn;
#[cfg(feature = "ths")]
mod ths;
#[cfg(feature = "trc")]
mod trc;
#[cfg(feature = "trd")]
mod trd;
#[cfg(feature = "trl")]
mod trl;
#[cfg(feature = "tll")]
mod tll;
#[cfg(feature = "tlb")]
mod tlb;
#[cfg(feature = "ttd")]
mod ttd;
#[cfg(feature = "ttm")]
mod ttm;
#[cfg(feature = "tut")]
mod tut;
#[cfg(feature = "txt")]
mod txt;
#[cfg(feature = "vbw")]
mod vbw;
#[cfg(feature = "vdr")]
mod vdr;
#[cfg(feature = "ver")]
mod ver;
#[cfg(feature = "vhw")]
mod vhw;
#[cfg(feature = "vlw")]
mod vlw;
#[cfg(feature = "vpw")]
mod vpw;
#[cfg(feature = "vtg")]
mod vtg;
#[cfg(feature = "vwr")]
mod vwr;
#[cfg(feature = "vwt")]
mod vwt;
#[cfg(feature = "vsd")]
mod vsd;
#[cfg(feature = "wcv")]
mod wcv;
#[cfg(feature = "wnc")]
mod wnc;
#[cfg(feature = "wpl")]
mod wpl;
#[cfg(feature = "xdr")]
mod xdr;
#[cfg(feature = "xte")]
mod xte;
#[cfg(feature = "xtr")]
mod xtr;
#[cfg(feature = "zda")]
mod zda;
#[cfg(feature = "zdl")]
mod zdl;
#[cfg(feature = "zfo")]
mod zfo;
#[cfg(feature = "ztg")]
mod ztg;

#[cfg(feature = "aam")]
pub use aam::*;
#[cfg(feature = "abk")]
pub use abk::*;
#[cfg(feature = "aca")]
pub use aca::*;
#[cfg(feature = "ack")]
pub use ack::*;
#[cfg(feature = "acn")]
pub use acn::*;
#[cfg(feature = "acs")]
pub use acs::*;
#[cfg(feature = "agl")]
pub use agl::*;
#[cfg(feature = "air")]
pub use air::*;
#[cfg(feature = "akd")]
pub use akd::*;
#[cfg(feature = "ala")]
pub use ala::*;
#[cfg(feature = "alc")]
pub use alc::*;
#[cfg(feature = "alf")]
pub use alf::*;
#[cfg(feature = "alm")]
pub use alm::*;
#[cfg(feature = "alr")]
pub use alr::*;
#[cfg(feature = "arc")]
pub use arc::*;
#[cfg(feature = "apb")]
pub use apb::*;
#[cfg(feature = "bec")]
pub use bec::*;
#[cfg(feature = "bod")]
pub use bod::*;
#[cfg(feature = "bwc")]
pub use bwc::*;
#[cfg(feature = "bwr")]
pub use bwr::*;
#[cfg(feature = "bww")]
pub use bww::*;
#[cfg(feature = "cur")]
pub use cur::*;
#[cfg(feature = "dbk")]
pub use dbk::*;
#[cfg(feature = "dbs")]
pub use dbs::*;
#[cfg(feature = "dbt")]
pub use dbt::*;
#[cfg(feature = "dcn")]
pub use dcn::*;
#[cfg(feature = "ddc")]
pub use ddc::*;
#[cfg(feature = "dor")]
pub use dor::*;
#[cfg(feature = "dpt")]
pub use dpt::*;
#[cfg(feature = "dsc")]
pub use dsc::*;
#[cfg(feature = "dse")]
pub use dse::*;
#[cfg(feature = "dsi")]
pub use dsi::*;
#[cfg(feature = "dsr")]
pub use dsr::*;
#[cfg(feature = "dtm")]
pub use dtm::*;
#[cfg(feature = "epm")]
pub use epm::*;
#[cfg(feature = "epv")]
pub use epv::*;
#[cfg(feature = "etl")]
pub use etl::*;
#[cfg(feature = "eve")]
pub use eve::*;
#[cfg(feature = "fir")]
pub use fir::*;
#[cfg(feature = "fsi")]
pub use fsi::*;
#[cfg(feature = "gbs")]
pub use gbs::*;
#[cfg(feature = "gdc")]
pub use gdc::*;
#[cfg(feature = "gen")]
pub use r#gen::*;
#[cfg(feature = "gfa")]
pub use gfa::*;
#[cfg(feature = "gga")]
pub use gga::*;
#[cfg(feature = "glc")]
pub use glc::*;
#[cfg(feature = "gll")]
pub use gll::*;
#[cfg(feature = "gmp")]
pub use gmp::*;
#[cfg(feature = "gns")]
pub use gns::*;
#[cfg(feature = "grs")]
pub use grs::*;
#[cfg(feature = "gsa")]
pub use gsa::*;
#[cfg(feature = "gst")]
pub use gst::*;
#[cfg(feature = "gsv")]
pub use gsv::*;
#[cfg(feature = "gxa")]
pub use gxa::*;
#[cfg(feature = "hbt")]
pub use hbt::*;
#[cfg(feature = "hcr")]
pub use hcr::*;
#[cfg(feature = "hdg")]
pub use hdg::*;
#[cfg(feature = "hdm")]
pub use hdm::*;
#[cfg(feature = "hdt")]
pub use hdt::*;
#[cfg(feature = "hmr")]
pub use hmr::*;
#[cfg(feature = "hms")]
pub use hms::*;
#[cfg(feature = "hrm")]
pub use hrm::*;
#[cfg(feature = "hsc")]
pub use hsc::*;
#[cfg(feature = "hss")]
pub use hss::*;
#[cfg(feature = "htc")]
pub use htc::*;
#[cfg(feature = "htd")]
pub use htd::*;
#[cfg(feature = "lcd")]
pub use lcd::*;
#[cfg(feature = "lr1")]
pub use lr1::*;
#[cfg(feature = "lr2")]
pub use lr2::*;
#[cfg(feature = "lr3")]
pub use lr3::*;
#[cfg(feature = "lrf")]
pub use lrf::*;
#[cfg(feature = "lri")]
pub use lri::*;
#[cfg(feature = "mda")]
pub use mda::*;
#[cfg(feature = "mla")]
pub use mla::*;
#[cfg(feature = "msk")]
pub use msk::*;
#[cfg(feature = "mss")]
pub use mss::*;
#[cfg(feature = "mta")]
pub use mta::*;
#[cfg(feature = "mtw")]
pub use mtw::*;
#[cfg(feature = "mwd")]
pub use mwd::*;
#[cfg(feature = "mwv")]
pub use mwv::*;
#[cfg(feature = "nrm")]
pub use nrm::*;
#[cfg(feature = "nrx")]
pub use nrx::*;
#[cfg(feature = "nak")]
pub use nak::*;
#[cfg(feature = "osd")]
pub use osd::*;
#[cfg(feature = "pashr")]
pub use pashr::*;
#[cfg(feature = "pcdin")]
pub use pcdin::*;
#[cfg(feature = "pgrme")]
pub use pgrme::*;
#[cfg(feature = "pgrmt")]
pub use pgrmt::*;
#[cfg(feature = "phtro")]
pub use phtro::*;
#[cfg(feature = "pklid")]
pub use pklid::*;
#[cfg(feature = "pklds")]
pub use pklds::*;
#[cfg(feature = "pklsh")]
pub use pklsh::*;
#[cfg(feature = "pknds")]
pub use pknds::*;
#[cfg(feature = "pknid")]
pub use pknid::*;
#[cfg(feature = "pknsh")]
pub use pknsh::*;
#[cfg(feature = "pkwdwpl")]
pub use pkwdwpl::*;
#[cfg(feature = "pmtk")]
pub use pmtk::*;
#[cfg(feature = "prc")]
pub use prc::*;
#[cfg(feature = "prdid")]
pub use prdid::*;
#[cfg(feature = "psoncms")]
pub use psoncms::*;
#[cfg(feature = "pskpdpt")]
pub use pskpdpt::*;
#[cfg(feature = "rmb")]
pub use rmb::*;
#[cfg(feature = "rma")]
pub use rma::*;
#[cfg(feature = "rmc")]
pub use rmc::*;
#[cfg(feature = "ror")]
pub use ror::*;
#[cfg(feature = "rot")]
pub use rot::*;
#[cfg(feature = "rpm")]
pub use rpm::*;
#[cfg(feature = "rsa")]
pub use rsa::*;
#[cfg(feature = "rsd")]
pub use rsd::*;
#[cfg(feature = "rte")]
pub use rte::*;
#[cfg(feature = "sm1")]
pub use sm1::*;
#[cfg(feature = "sm2")]
pub use sm2::*;
#[cfg(feature = "sm3")]
pub use sm3::*;
#[cfg(feature = "sm4")]
pub use sm4::*;
#[cfg(feature = "smb")]
pub use smb::*;
#[cfg(feature = "smv")]
pub use smv::*;
#[cfg(feature = "spw")]
pub use spw::*;
#[cfg(feature = "ssd")]
pub use ssd::*;
#[cfg(feature = "stn")]
pub use stn::*;
#[cfg(feature = "ths")]
pub use ths::*;
#[cfg(feature = "trc")]
pub use trc::*;
#[cfg(feature = "trd")]
pub use trd::*;
#[cfg(feature = "trl")]
pub use trl::*;
#[cfg(feature = "tll")]
pub use tll::*;
#[cfg(feature = "tlb")]
pub use tlb::*;
#[cfg(feature = "ttd")]
pub use ttd::*;
#[cfg(feature = "ttm")]
pub use ttm::*;
#[cfg(feature = "tut")]
pub use tut::*;
#[cfg(feature = "txt")]
pub use txt::*;
#[cfg(feature = "vbw")]
pub use vbw::*;
#[cfg(feature = "vdr")]
pub use vdr::*;
#[cfg(feature = "ver")]
pub use ver::*;
#[cfg(feature = "vhw")]
pub use vhw::*;
#[cfg(feature = "vlw")]
pub use vlw::*;
#[cfg(feature = "vpw")]
pub use vpw::*;
#[cfg(feature = "vtg")]
pub use vtg::*;
#[cfg(feature = "vwr")]
pub use vwr::*;
#[cfg(feature = "vwt")]
pub use vwt::*;
#[cfg(feature = "vsd")]
pub use vsd::*;
#[cfg(feature = "wcv")]
pub use wcv::*;
#[cfg(feature = "wnc")]
pub use wnc::*;
#[cfg(feature = "wpl")]
pub use wpl::*;
#[cfg(feature = "xdr")]
pub use xdr::*;
#[cfg(feature = "xte")]
pub use xte::*;
#[cfg(feature = "xtr")]
pub use xtr::*;
#[cfg(feature = "zda")]
pub use zda::*;
#[cfg(feature = "zdl")]
pub use zdl::*;
#[cfg(feature = "zfo")]
pub use zfo::*;
#[cfg(feature = "ztg")]
pub use ztg::*;
