//! Field parsing and formatting helpers for NMEA sentence fields.
//!
//! [`FieldReader`] reads fields sequentially from a parsed frame.
//! [`FieldWriter`] builds fields sequentially for encoding.

use core::fmt::Write as _;

use crate::EncodeError;
use crate::frame::{push_hex_upper, validate_encode_address, xor_checksum};

/// Sequential field reader for NMEA sentence parsing.
///
/// Wraps a slice of `&str` fields and reads them in order,
/// advancing an internal index after each read.
pub(crate) struct FieldReader<'a> {
    fields: &'a [&'a str],
    idx: usize,
}

#[cfg_attr(
    not(feature = "nmea"),
    expect(
        dead_code,
        reason = "several field helpers are exercised only by sentence features absent from a single-feature build"
    )
)]
impl<'a> FieldReader<'a> {
    pub(crate) fn new(fields: &'a [&'a str]) -> Self {
        Self { fields, idx: 0 }
    }

    /// Read an optional f32 and advance.
    pub(crate) fn f32(&mut self) -> Option<f32> {
        let val = self.fields.get(self.idx).and_then(|f| {
            if f.is_empty() {
                None
            } else {
                f.parse::<f32>().ok().filter(|v| v.is_finite())
            }
        });
        self.idx += 1;
        val
    }

    /// Read an optional f64 and advance.
    pub(crate) fn f64(&mut self) -> Option<f64> {
        let val = self.fields.get(self.idx).and_then(|f| {
            if f.is_empty() {
                None
            } else {
                f.parse::<f64>().ok().filter(|v| v.is_finite())
            }
        });
        self.idx += 1;
        val
    }

    /// Read an optional u8 and advance.
    pub(crate) fn u8(&mut self) -> Option<u8> {
        let val = self.fields.get(self.idx).and_then(|f| {
            if f.is_empty() {
                None
            } else {
                f.parse::<u8>().ok()
            }
        });
        self.idx += 1;
        val
    }

    /// Read an optional u32 and advance.
    pub(crate) fn u32(&mut self) -> Option<u32> {
        let val = self.fields.get(self.idx).and_then(|f| {
            if f.is_empty() {
                None
            } else {
                f.parse::<u32>().ok()
            }
        });
        self.idx += 1;
        val
    }

    /// Read an optional i8 and advance.
    pub(crate) fn i8(&mut self) -> Option<i8> {
        let val = self.fields.get(self.idx).and_then(|f| {
            if f.is_empty() {
                None
            } else {
                f.parse::<i8>().ok()
            }
        });
        self.idx += 1;
        val
    }

    /// Read an optional u16 and advance.
    pub(crate) fn u16(&mut self) -> Option<u16> {
        let val = self.fields.get(self.idx).and_then(|f| {
            if f.is_empty() { None } else { f.parse::<u16>().ok() }
        });
        self.idx += 1;
        val
    }

    /// Read an integer carried by a decimal (`x.x`) field and advance.
    /// A fractional or out-of-range value becomes `None`.
    pub(crate) fn u16_from_decimal(&mut self) -> Option<u16> {
        let val = self.fields.get(self.idx).and_then(|f| {
            let (int, frac) = f.split_once('.').unwrap_or((f, ""));
            if frac.bytes().all(|b| b == b'0') { int.parse::<u16>().ok() } else { None }
        });
        self.idx += 1;
        val
    }

    /// Read an optional i16 and advance.
    #[cfg_attr(not(feature = "lcd"), expect(dead_code, reason = "used by LCD"))]
    pub(crate) fn i16(&mut self) -> Option<i16> {
        let val = self.fields.get(self.idx).and_then(|f| {
            if f.is_empty() { None } else { f.parse::<i16>().ok() }
        });
        self.idx += 1;
        val
    }

    /// Read an optional i32 and advance.
    #[expect(dead_code, reason = "reserved for future sentence types")]
    pub(crate) fn i32(&mut self) -> Option<i32> {
        let val = self.fields.get(self.idx).and_then(|f| {
            if f.is_empty() { None } else { f.parse::<i32>().ok() }
        });
        self.idx += 1;
        val
    }

    /// Read an optional single character and advance.
    pub(crate) fn char(&mut self) -> Option<char> {
        let val = self.fields.get(self.idx).and_then(|field| {
            let mut chars = field.chars();
            let first = chars.next()?;
            chars.next().is_none().then_some(first)
        });
        self.idx += 1;
        val
    }

    /// Read an optional non-empty string and advance.
    pub(crate) fn string(&mut self) -> Option<String> {
        let val = self.fields.get(self.idx).and_then(|f| {
            if f.is_empty() {
                None
            } else {
                Some((*f).to_string())
            }
        });
        self.idx += 1;
        val
    }

    /// Skip one field (fixed indicator) and advance.
    pub(crate) fn skip(&mut self) {
        self.idx += 1;
    }
}

/// Tiny stack-allocated ASCII formatting buffer used for zero-allocation coordinate formatting.
struct StackBuf {
    buf: [u8; 48],
    len: usize,
}

impl StackBuf {
    fn new() -> Self {
        Self {
            buf: [0; 48],
            len: 0,
        }
    }

    fn as_str(&self) -> &str {
        core::str::from_utf8(&self.buf[..self.len]).unwrap_or("")
    }
}

impl core::fmt::Write for StackBuf {
    fn write_str(&mut self, s: &str) -> core::fmt::Result {
        let bytes = s.as_bytes();
        let end = self.len.saturating_add(bytes.len());
        if end > self.buf.len() {
            return Err(core::fmt::Error);
        }
        self.buf[self.len..end].copy_from_slice(bytes);
        self.len = end;
        Ok(())
    }
}

/// Fast decimal formatting for unsigned integers without `core::fmt` overhead.
#[inline]
fn push_u32_decimal(buf: &mut String, mut n: u32) {
    let mut digits = [0u8; 10];
    let mut idx = 10;
    loop {
        idx -= 1;
        digits[idx] = b'0' + (n % 10) as u8;
        n /= 10;
        if n == 0 {
            break;
        }
    }
    if let Ok(s) = core::str::from_utf8(&digits[idx..]) {
        buf.push_str(s);
    }
}

/// Fast decimal formatting for signed integers without `core::fmt` overhead.
#[inline]
fn push_i32_decimal(buf: &mut String, n: i32) {
    if n < 0 {
        buf.push('-');
    }
    push_u32_decimal(buf, n.unsigned_abs());
}

enum FieldSink<'a> {
    Vec(Vec<String>),
    Wire(&'a mut String),
}

/// Sequential field writer for NMEA sentence encoding.
///
/// Builds either a `Vec<String>` of field values (for [`NmeaEncodable::encode`])
/// or writes directly into a single wire-format `String` buffer (for [`encode_wire_into`]).
pub(crate) struct FieldWriter<'a> {
    sink: FieldSink<'a>,
    error: Option<EncodeError>,
    wire_char_error: Option<EncodeError>,
}

#[cfg_attr(
    not(feature = "nmea"),
    expect(
        dead_code,
        reason = "several field helpers are exercised only by sentence features absent from a single-feature build"
    )
)]
impl<'a> FieldWriter<'a> {
    pub(crate) fn new() -> FieldWriter<'static> {
        FieldWriter {
            sink: FieldSink::Vec(Vec::new()),
            error: None,
            wire_char_error: None,
        }
    }

    fn for_wire(buf: &'a mut String, prefix: char, talker: &str, sentence_type: &str) -> Self {
        buf.clear();
        if buf.capacity() < 82 {
            buf.reserve(82);
        }
        buf.push(prefix);
        buf.push_str(talker);
        buf.push_str(sentence_type);
        Self {
            sink: FieldSink::Wire(buf),
            error: None,
            wire_char_error: None,
        }
    }

    #[inline]
    fn push_empty(&mut self) {
        match &mut self.sink {
            FieldSink::Vec(fields) => fields.push(String::new()),
            FieldSink::Wire(buf) => buf.push(','),
        }
    }

    #[inline]
    fn push_display<T: core::fmt::Display>(&mut self, value: T) {
        match &mut self.sink {
            FieldSink::Vec(fields) => fields.push(value.to_string()),
            FieldSink::Wire(buf) => {
                buf.push(',');
                let _ = write!(buf, "{value}");
            }
        }
    }

    #[inline]
    fn push_u32_val(&mut self, value: u32) {
        match &mut self.sink {
            FieldSink::Vec(fields) => {
                let mut s = String::with_capacity(10);
                push_u32_decimal(&mut s, value);
                fields.push(s);
            }
            FieldSink::Wire(buf) => {
                buf.push(',');
                push_u32_decimal(buf, value);
            }
        }
    }

    #[inline]
    fn push_i32_val(&mut self, value: i32) {
        match &mut self.sink {
            FieldSink::Vec(fields) => {
                let mut s = String::with_capacity(11);
                push_i32_decimal(&mut s, value);
                fields.push(s);
            }
            FieldSink::Wire(buf) => {
                buf.push(',');
                push_i32_decimal(buf, value);
            }
        }
    }

    /// Write an optional f32. `None` becomes an empty field; `-0.0` becomes `"0"`.
    /// Non-finite values record an error, returned by [`Self::finish`].
    pub(crate) fn f32(&mut self, value: Option<f32>) {
        if value.is_some_and(|v| !v.is_finite()) {
            self.error.get_or_insert(EncodeError::NonFiniteNumber);
            self.push_empty();
            return;
        }
        match value {
            Some(v) => self.push_display(if v == 0.0 { 0.0 } else { v }),
            None => self.push_empty(),
        }
    }

    /// Write an optional f32 with one decimal place and normalize negative zero.
    #[cfg(feature = "hcr")]
    pub(crate) fn f32_one_decimal(&mut self, value: Option<f32>) {
        match value {
            Some(v) if v.is_finite() => {
                let v = if v == 0.0 { 0.0 } else { v };
                self.push_display(format_args!("{v:.1}"));
            }
            Some(_) => {
                self.error.get_or_insert(EncodeError::NonFiniteNumber);
                self.push_empty();
            }
            None => self.push_empty(),
        }
    }

    /// Write an optional f64 without narrowing it. Non-finite values record an error.
    pub(crate) fn f64(&mut self, value: Option<f64>) {
        match value {
            Some(v) if v.is_finite() => self.push_display(if v == 0.0 { 0.0 } else { v }),
            Some(_) => {
                self.error.get_or_insert(EncodeError::NonFiniteNumber);
                self.push_empty();
            }
            None => self.push_empty(),
        }
    }

    /// Write an optional u8. `None` → empty field.
    pub(crate) fn u8(&mut self, value: Option<u8>) {
        match value {
            Some(v) => self.push_u32_val(u32::from(v)),
            None => self.push_empty(),
        }
    }

    /// Write an optional u32. `None` → empty field.
    pub(crate) fn u32(&mut self, value: Option<u32>) {
        match value {
            Some(v) => self.push_u32_val(v),
            None => self.push_empty(),
        }
    }

    /// Write an optional u16. `None` → empty field.
    pub(crate) fn u16(&mut self, value: Option<u16>) {
        match value {
            Some(v) => self.push_u32_val(u32::from(v)),
            None => self.push_empty(),
        }
    }

    /// Write an optional u8 with at least `width` decimal digits.
    pub(crate) fn u8_padded(&mut self, value: Option<u8>, width: usize) {
        self.u32_padded(value.map(u32::from), width);
    }

    /// Write an optional i8 with at least `digits` digits, excluding its sign.
    pub(crate) fn i8_padded(&mut self, value: Option<i8>, digits: usize) {
        match value {
            Some(v) => {
                let width = digits + usize::from(v.is_negative());
                self.push_display(format_args!("{v:0width$}"));
            }
            None => self.push_empty(),
        }
    }

    /// Write an optional integer with at least `width` decimal digits.
    pub(crate) fn u16_padded(&mut self, value: Option<u16>, width: usize) {
        match value {
            Some(v) => self.push_display(format_args!("{v:0width$}")),
            None => self.push_empty(),
        }
    }

    /// Write an optional u32 with at least `width` decimal digits.
    pub(crate) fn u32_padded(&mut self, value: Option<u32>, width: usize) {
        match value {
            Some(v) => self.push_display(format_args!("{v:0width$}")),
            None => self.push_empty(),
        }
    }

    /// Write a signed integer with at least `digits` digits, excluding its sign.
    #[cfg(feature = "lcd")]
    pub(crate) fn i16_padded(&mut self, value: Option<i16>, digits: usize) {
        match value {
            Some(v) => {
                let width = digits + usize::from(v.is_negative());
                self.push_display(format_args!("{v:0width$}"));
            }
            None => self.push_empty(),
        }
    }

    /// Write an optional i32. `None` → empty field.
    #[expect(dead_code, reason = "reserved for future sentence types")]
    pub(crate) fn i32(&mut self, value: Option<i32>) {
        match value {
            Some(v) => self.push_i32_val(v),
            None => self.push_empty(),
        }
    }

    /// Write an optional char. `None` → empty field.
    pub(crate) fn char(&mut self, value: Option<char>) {
        match value {
            Some(c) => match &mut self.sink {
                FieldSink::Vec(fields) => fields.push(c.to_string()),
                FieldSink::Wire(buf) => {
                    if !c.is_ascii() || matches!(c, ',' | '*' | '\r' | '\n') {
                        self.wire_char_error
                            .get_or_insert(EncodeError::InvalidFieldCharacter(c));
                        buf.push(',');
                    } else {
                        buf.push(',');
                        buf.push(c);
                    }
                }
            },
            None => self.push_empty(),
        }
    }

    /// Write an optional latitude in NMEA `DDMM.MMMM` form (integer part zero-padded
    /// to 4 digits). `None` → empty field.
    pub(crate) fn lat(&mut self, value: Option<f64>) {
        self.push_coord(value, 4, 90.0);
    }

    /// Write an optional longitude in NMEA `DDDMM.MMMM` form (integer part zero-padded
    /// to 5 digits). `None` → empty field.
    pub(crate) fn lon(&mut self, value: Option<f64>) {
        self.push_coord(value, 5, 180.0);
    }

    /// Format a coordinate by zero-padding the integer part to `int_width` digits and
    /// keeping the fractional part as the shortest `f64` representation. The value must
    /// be a valid non-negative DDMM magnitude — the N/S·E/W sign lives in a separate
    /// indicator field. Invalid values record `EncodeError::InvalidCoordinate`
    /// (surfaced by `finish()`) and emit an empty field. `-0.0` is normalized to `0.0`.
    fn push_coord(&mut self, value: Option<f64>, int_width: usize, max_degrees: f64) {
        let v = match value {
            Some(v) if valid_ddmm(v, max_degrees) => v,
            Some(_) => {
                if self.error.is_none() {
                    self.error = Some(EncodeError::InvalidCoordinate);
                }
                self.push_empty();
                return;
            }
            None => {
                self.push_empty();
                return;
            }
        };
        let v = if v == 0.0 { 0.0 } else { v }; // normalize -0.0
        let mut raw = StackBuf::new();
        let _ = write!(raw, "{v}");
        let s = raw.as_str();
        let (int, frac) = match s.split_once('.') {
            Some((int, frac)) => (int, frac),
            None => (s, "0"),
        };
        let pad = int_width.saturating_sub(int.len());
        match &mut self.sink {
            FieldSink::Vec(fields) => {
                let mut field = String::with_capacity(pad + int.len() + 1 + frac.len());
                for _ in 0..pad {
                    field.push('0');
                }
                field.push_str(int);
                field.push('.');
                field.push_str(frac);
                fields.push(field);
            }
            FieldSink::Wire(buf) => {
                buf.push(',');
                for _ in 0..pad {
                    buf.push('0');
                }
                buf.push_str(int);
                buf.push('.');
                buf.push_str(frac);
            }
        }
    }

    /// Write a fixed indicator character (always emitted).
    pub(crate) fn fixed(&mut self, c: char) {
        self.char(Some(c));
    }

    /// Write an optional string. `None` → empty field. A value containing `,`, `*`,
    /// `\r`, `\n`, or a non-ASCII character records `EncodeError::InvalidFieldCharacter`
    /// (surfaced by `finish()`) and emits an empty field.
    pub(crate) fn string(&mut self, value: Option<&str>) {
        match value {
            Some(s) => {
                if s.as_bytes()
                    .iter()
                    .any(|&b| !b.is_ascii() || matches!(b, b',' | b'*' | b'\r' | b'\n'))
                {
                    if let Some(c) = s
                        .chars()
                        .find(|&c| !c.is_ascii() || matches!(c, ',' | '*' | '\r' | '\n'))
                    {
                        self.error
                            .get_or_insert(EncodeError::InvalidFieldCharacter(c));
                    }
                    self.push_empty();
                } else {
                    match &mut self.sink {
                        FieldSink::Vec(fields) => fields.push(s.to_string()),
                        FieldSink::Wire(buf) => {
                            buf.push(',');
                            buf.push_str(s);
                        }
                    }
                }
            }
            None => self.push_empty(),
        }
    }

    /// Consume and return the built field list, or the first recorded encode error.
    pub(crate) fn finish(self) -> Result<Vec<String>, EncodeError> {
        if let Some(e) = self.error {
            return Err(e);
        }
        match self.sink {
            FieldSink::Vec(fields) => Ok(fields),
            FieldSink::Wire(_) => Ok(Vec::new()),
        }
    }

    fn finish_wire(
        self,
        prefix: char,
        talker: &str,
        sentence_type: &str,
    ) -> Result<(), EncodeError> {
        if let Some(e) = self.error {
            if let FieldSink::Wire(buf) = self.sink {
                buf.clear();
            }
            return Err(e);
        }
        if let Err(e) = validate_encode_address(prefix, talker, sentence_type) {
            if let FieldSink::Wire(buf) = self.sink {
                buf.clear();
            }
            return Err(e);
        }
        if let Some(e) = self.wire_char_error {
            if let FieldSink::Wire(buf) = self.sink {
                buf.clear();
            }
            return Err(e);
        }
        let FieldSink::Wire(buf) = self.sink else {
            return Ok(());
        };
        let checksum = xor_checksum(&buf.as_bytes()[1..]);
        buf.push('*');
        push_hex_upper(buf, checksum);
        buf.push_str("\r\n");
        Ok(())
    }
}

/// Encode a sentence directly into a caller-provided `String` buffer.
pub(crate) fn encode_wire_into<T: NmeaEncodable + ?Sized>(
    talker: &str,
    out: &mut String,
    write_fields: impl FnOnce(&mut FieldWriter<'_>),
) -> Result<(), EncodeError> {
    let talker = if T::PROPRIETARY { "" } else { talker };
    let mut writer = FieldWriter::for_wire(out, T::PREFIX, talker, T::SENTENCE_TYPE);
    write_fields(&mut writer);
    writer.finish_wire(T::PREFIX, talker, T::SENTENCE_TYPE)
}

fn valid_ddmm(value: f64, max_degrees: f64) -> bool {
    if !value.is_finite() || value < 0.0 {
        return false;
    }
    let degrees = (value / 100.0).floor();
    let minutes = value - degrees * 100.0;
    minutes < 60.0
        && degrees <= max_degrees
        && (degrees < max_degrees || minutes == 0.0)
}

impl Default for FieldWriter<'static> {
    fn default() -> Self {
        Self::new()
    }
}

/// Trait for NMEA sentence types that can be encoded to wire format.
///
/// Provides `SENTENCE_TYPE` and `encode()` — the `to_sentence()` default
/// method combines them with [`encode_frame()`](crate::encode_frame) to
/// produce a complete NMEA sentence with checksum.
///
/// # Standard sentences
///
/// ```
/// #[cfg(feature = "dpt")]
/// {
///     use nmea_0183_rs::nmea::{NmeaEncodable, sentences::Dpt};
///
///     let dpt = Dpt { depth: Some(4.1), offset: Some(0.0), rangescale: None };
///     let sentence = dpt.to_sentence("II").expect("encode");
///     assert!(sentence.starts_with("$IIDPT,"));
/// }
/// ```
///
/// # Proprietary sentences
///
/// Proprietary types (`$P...`) set [`SENTENCE_TYPE`](Self::SENTENCE_TYPE) to the full
/// address (e.g. `"PASHR"`, `"PSKPDPT"`) and [`PROPRIETARY`](Self::PROPRIETARY) to `true`.
/// `to_sentence` then ignores the `talker` argument and emits the full address.
pub trait NmeaEncodable {
    /// The NMEA sentence prefix. Standard sentences use `$`; encapsulation
    /// sentences may override this with `!`.
    const PREFIX: char = '$';

    /// The wire address: the 3-character type for standard sentences (e.g. `"RMC"`),
    /// or the full address for proprietary sentences (e.g. `"PSKPDPT"`).
    const SENTENCE_TYPE: &'static str;

    /// `true` when [`SENTENCE_TYPE`](Self::SENTENCE_TYPE) is a full proprietary address.
    /// [`to_sentence`](Self::to_sentence) then ignores the `talker` argument.
    const PROPRIETARY: bool = false;

    /// Encode fields into a `Vec` of strings in wire order.
    fn encode(&self) -> Result<Vec<String>, EncodeError>;

    /// Encode into a complete NMEA 0183 sentence with checksum and `\r\n`.
    ///
    /// For standard sentences the `talker` is prepended to `SENTENCE_TYPE`. For
    /// proprietary sentences (`PROPRIETARY == true`) the `talker` is ignored — a
    /// proprietary address carries no talker — and `SENTENCE_TYPE` is the full address.
    fn to_sentence(&self, talker: &str) -> Result<String, EncodeError> {
        let mut out = String::with_capacity(82);
        self.to_sentence_into(talker, &mut out)?;
        Ok(out)
    }

    /// Encode into a caller-provided `String` buffer without allocating when reused.
    ///
    /// Clears `out` before writing the complete NMEA 0183 sentence with checksum and `\r\n`.
    fn to_sentence_into(&self, talker: &str, out: &mut String) -> Result<(), EncodeError> {
        let fields = self.encode()?;
        let field_refs: Vec<&str> = fields.iter().map(String::as_str).collect();
        let talker = if Self::PROPRIETARY { "" } else { talker };
        crate::encode_frame_into(out, Self::PREFIX, talker, Self::SENTENCE_TYPE, &field_refs)
    }

    /// Encode into a complete sentence and enforce the strict NMEA wire rules.
    fn to_sentence_strict(&self, talker: &str) -> Result<String, crate::StrictEncodeError> {
        let mut out = String::with_capacity(82);
        self.to_sentence_strict_into(talker, &mut out)?;
        Ok(out)
    }

    /// Encode into a caller-provided `String` buffer and enforce the strict NMEA wire rules.
    fn to_sentence_strict_into(
        &self,
        talker: &str,
        out: &mut String,
    ) -> Result<(), crate::StrictEncodeError> {
        self.to_sentence_into(talker, out)?;
        crate::validate_sentence(out)?;
        Ok(())
    }
}

/// Convert an NMEA `DDMM.MMMM` coordinate to decimal degrees.
///
/// NMEA sentences encode latitude as `DDMM.MMMM` (degrees + minutes) and
/// longitude as `DDDMM.MMMM`. AIS and most application code use decimal degrees.
/// The sign (N/S, E/W) is not part of `ddmm` — apply it after conversion.
///
/// # Example
///
/// ```
/// use nmea_0183_rs::nmea::ddmm_to_decimal;
///
/// // 4807.038 → 48°07.038′ → 48.1173°
/// let lat = ddmm_to_decimal(4807.038);
/// assert!((lat - 48.1173).abs() < 0.0001);
/// ```
pub fn ddmm_to_decimal(ddmm: f64) -> f64 {
    let degrees = (ddmm / 100.0).floor();
    let minutes = ddmm - degrees * 100.0;
    degrees + minutes / 60.0
}

/// Convert decimal degrees to an NMEA `DDMM.MMMM` coordinate.
///
/// This is the inverse of [`ddmm_to_decimal`]. The sign is not encoded —
/// strip it before calling and re-apply the N/S or E/W indicator separately.
///
/// # Example
///
/// ```
/// use nmea_0183_rs::nmea::decimal_to_ddmm;
///
/// // 48.1173° → 48°07.038′ → 4807.038
/// let ddmm = decimal_to_ddmm(48.1173);
/// assert!((ddmm - 4807.038).abs() < 0.001);
/// ```
pub fn decimal_to_ddmm(decimal: f64) -> f64 {
    let degrees = decimal.floor();
    let minutes = (decimal - degrees) * 60.0;
    let ddmm = degrees * 100.0 + minutes;
    // Rounding can bring the minutes up to 60: carry them into the degrees.
    if ddmm - degrees * 100.0 >= 60.0 {
        (degrees + 1.0) * 100.0
    } else {
        ddmm
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reader_char_requires_exactly_one_character() {
        let fields = &["T", "", "AB", "é"];
        let mut r = FieldReader::new(fields);
        assert_eq!(r.char(), Some('T'));
        assert_eq!(r.char(), None);
        assert_eq!(r.char(), None);
        assert_eq!(r.char(), Some('é'));
    }

    #[test]
    fn reader_f32() {
        let fields = &["270.0", "", "abc"];
        let mut r = FieldReader::new(fields);
        assert_eq!(r.f32(), Some(270.0));
        assert_eq!(r.f32(), None);
        assert_eq!(r.f32(), None); // invalid
    }

    #[test]
    fn reader_past_end() {
        let fields: &[&str] = &[];
        let mut r = FieldReader::new(fields);
        assert_eq!(r.f32(), None);
        assert_eq!(r.char(), None);
    }

    #[test]
    fn reader_skip() {
        let fields = &["10.0", "T", "20.0"];
        let mut r = FieldReader::new(fields);
        assert_eq!(r.f32(), Some(10.0));
        r.skip();
        assert_eq!(r.f32(), Some(20.0));
    }

    #[test]
    fn reader_string() {
        let fields = &["DEST", ""];
        let mut r = FieldReader::new(fields);
        assert_eq!(r.string(), Some("DEST".to_string()));
        assert_eq!(r.string(), None);
    }

    #[test]
    #[cfg(feature = "tlb")]
    fn reader_u16_from_decimal() {
        let fields = &["2", "2.0", "1023", "2.5", "65536", "", ".0", "-1"];
        let mut r = FieldReader::new(fields);
        let values: Vec<_> = (0..9).map(|_| r.u16_from_decimal()).collect();
        assert_eq!(
            values,
            [Some(2), Some(2), Some(1023), None, None, None, None, None, None]
        );
    }

    #[test]
    fn writer_roundtrip() {
        let mut w = FieldWriter::new();
        w.f32(Some(270.0));
        w.fixed('T');
        w.f32(None);
        w.fixed('M');
        let fields = w.finish().expect("encode");
        assert_eq!(fields, vec!["270", "T", "", "M"]);
    }

    #[test]
    fn ddmm_to_decimal_lat() {
        // 4807.038 → 48°07.038′ → 48.1173°
        let result = ddmm_to_decimal(4807.038);
        assert!((result - 48.1173).abs() < 0.0001);
    }

    #[test]
    fn ddmm_to_decimal_lon() {
        // 01131.000 → 11°31.000′ → 11.5167°
        let result = ddmm_to_decimal(1131.0);
        assert!((result - 11.5167).abs() < 0.0001);
    }

    #[test]
    fn decimal_to_ddmm_lat() {
        // 48.1173° → 4807.038
        let result = decimal_to_ddmm(48.1173);
        assert!((result - 4807.038).abs() < 0.001);
    }

    #[test]
    fn decimal_to_ddmm_carries_rounded_minutes() {
        assert_eq!(decimal_to_ddmm(2.999_999_999_999_999_6), 300.0);
        assert_eq!(decimal_to_ddmm(47.999_999_999_999_99), 4800.0);
        assert_eq!(decimal_to_ddmm(-0.0), 0.0);
    }

    #[test]
    fn decimal_to_ddmm_roundtrip() {
        let original = 5132.5200_f64;
        let roundtrip = decimal_to_ddmm(ddmm_to_decimal(original));
        assert!((roundtrip - original).abs() < 0.0001);
    }

    #[test]
    fn writer_non_finite_is_an_error() {
        for value in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
            let mut w = FieldWriter::new();
            w.f32(Some(value));
            assert_eq!(w.finish(), Err(EncodeError::NonFiniteNumber));
        }
    }

    #[test]
    fn writer_optional_floats_and_neg_zero() {
        let mut w = FieldWriter::new();
        w.f32(None);
        w.f32(Some(-0.0));
        w.f32(Some(12.5));
        assert_eq!(w.finish().expect("encode"), vec!["", "0", "12.5"]);
    }

    #[test]
    fn writer_non_finite_preserves_first_error() {
        let mut w = FieldWriter::new();
        w.string(Some("bad,field"));
        w.f32(Some(f32::NAN));
        assert_eq!(w.finish(), Err(EncodeError::InvalidFieldCharacter(',')));
    }

    #[test]
    fn reader_rejects_non_finite() {
        let fields = &["NaN", "inf", "-inf", "12.5"];
        let mut r = FieldReader::new(fields);
        assert_eq!(r.f32(), None); // "NaN"
        assert_eq!(r.f64(), None); // "inf"
        assert_eq!(r.f64(), None); // "-inf"
        assert_eq!(r.f32(), Some(12.5)); // finite still parses
    }

    #[test]
    fn writer_lat_lon_zero_pads_degrees() {
        let mut w = FieldWriter::new();
        w.lon(Some(454.5784));   // 004°54.5784' → 5-digit integer part
        w.lat(Some(837.038));    // 08°37.038'   → 4-digit integer part
        w.lon(Some(1131.0));     // 011°31'      → no fractional part
        w.lat(Some(4807.038));   // already 4 digits, unchanged
        w.lat(None);             // empty field
        let fields = w.finish().expect("encode");
        assert_eq!(fields, vec!["00454.5784", "0837.038", "01131.0", "4807.038", ""]);
    }

    #[test]
    fn writer_coord_integer_emits_decimal_point() {
        let mut w = FieldWriter::new();
        w.lat(Some(0.0));       // equator  → "0000.0"
        w.lon(Some(0.0));       // meridian → "00000.0"
        w.lat(Some(1131.0));    // 11°31.0' → "1131.0"
        w.lon(Some(1131.0));    // → "01131.0"
        assert_eq!(
            w.finish().expect("encode"),
            vec!["0000.0", "00000.0", "1131.0", "01131.0"]
        );
    }

    #[test]
    fn writer_coord_rejects_nan_and_negative() {
        let mut w = FieldWriter::new();
        w.lat(Some(f64::NAN));
        assert_eq!(w.finish(), Err(EncodeError::InvalidCoordinate));

        let mut w = FieldWriter::new();
        w.lon(Some(f64::INFINITY));
        assert_eq!(w.finish(), Err(EncodeError::InvalidCoordinate));

        let mut w = FieldWriter::new();
        w.lat(Some(-4807.038));
        assert_eq!(w.finish(), Err(EncodeError::InvalidCoordinate));
    }

    #[test]
    fn writer_rejects_invalid_ddmm_coordinates() {
        for value in [1260.0, 9000.0001, 9060.0, 9999.0] {
            let mut writer = FieldWriter::new();
            writer.lat(Some(value));
            assert_eq!(writer.finish(), Err(EncodeError::InvalidCoordinate));
        }

        for value in [1260.0, 18000.0001, 18060.0, 18100.0] {
            let mut writer = FieldWriter::new();
            writer.lon(Some(value));
            assert_eq!(writer.finish(), Err(EncodeError::InvalidCoordinate));
        }
    }

    #[test]
    fn writer_accepts_ddmm_coordinate_boundaries() {
        let mut writer = FieldWriter::new();
        writer.lat(Some(0.0));
        writer.lat(Some(5959.9999));
        writer.lat(Some(9000.0));
        writer.lon(Some(0.0));
        writer.lon(Some(17959.9999));
        writer.lon(Some(18000.0));
        assert!(writer.finish().is_ok());
    }

    #[test]
    fn writer_coord_normalizes_neg_zero() {
        let mut w = FieldWriter::new();
        w.lat(Some(-0.0));
        assert_eq!(w.finish().expect("encode"), vec!["0000.0"]);
    }

    #[test]
    fn writer_string_rejects_delimiters() {
        let mut w = FieldWriter::new();
        w.string(Some("a,b"));
        assert_eq!(w.finish(), Err(EncodeError::InvalidFieldCharacter(',')));

        let mut w = FieldWriter::new();
        w.string(Some("line\r\nbreak"));
        assert_eq!(w.finish(), Err(EncodeError::InvalidFieldCharacter('\r')));

        let mut w = FieldWriter::new();
        w.string(Some("caf\u{e9}")); // non-ASCII
        assert!(matches!(
            w.finish(),
            Err(EncodeError::InvalidFieldCharacter(_))
        ));
    }
}
