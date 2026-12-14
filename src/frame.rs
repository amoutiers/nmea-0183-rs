use crate::FrameError;

/// A parsed NMEA 0183 frame with references into the original input.
///
/// The frame layer handles:
/// - `$` (parametric) and `!` (encapsulation) prefix detection
/// - IEC 61162-450 tag block stripping
/// - XOR checksum validation
/// - Talker ID + sentence type extraction
/// - Proprietary sentence detection (`$P...`)
/// - ASCII data validation and field splitting by `,`
///
/// # Proprietary sentences
///
/// Per NMEA 0183, addresses starting with `P` are proprietary. For these,
/// `talker` is `""` and `sentence_type` is the full address (e.g. `"PASHR"`,
/// `"PSKPDPT"`). For standard sentences, `talker` is the 2-char talker ID
/// and `sentence_type` is the 3-char type code.
#[derive(Debug, Clone, PartialEq)]
pub struct NmeaFrame<'a> {
    /// Sentence prefix: `$` for parametric sentences, `!` for encapsulation sentences.
    pub prefix: char,
    /// Talker identifier (typically 2 letters, e.g. "GP", "WI", "AI").
    /// Empty (`""`) for proprietary sentences (`$P...`).
    pub talker: &'a str,
    /// Sentence type. For standard sentences: 3 characters (e.g. "RMC", "MWD").
    /// For proprietary sentences: the full address (e.g. "PASHR", "PSKPDPT").
    pub sentence_type: &'a str,
    /// Comma-separated payload fields (after talker+type, before checksum).
    pub fields: Vec<&'a str>,
    /// IEC 61162-450 tag block content, if present.
    pub tag_block: Option<&'a str>,
}

/// A borrowed view of a parsed NMEA 0183 frame backed by a caller-owned field buffer.
///
/// Returned by [`parse_frame_into`] and [`crate::parse_frame_strict_into`] to
/// enable zero-allocation frame parsing in hot loops.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NmeaFrameRef<'a, 'b> {
    /// Sentence prefix: `$` for parametric sentences, `!` for encapsulation sentences.
    pub prefix: char,
    /// Talker identifier (empty `""` for proprietary `$P...` sentences).
    pub talker: &'a str,
    /// Sentence type (3-char standard code or full proprietary address).
    pub sentence_type: &'a str,
    /// Comma-separated payload fields (after talker+type, before checksum).
    pub fields: &'b [&'a str],
    /// IEC 61162-450 tag block content, if present.
    pub tag_block: Option<&'a str>,
}

impl NmeaFrameRef<'_, '_> {
    /// Re-encode this frame into a newly allocated NMEA 0183 sentence string.
    pub fn to_sentence(&self) -> Result<String, crate::EncodeError> {
        let mut out = String::new();
        self.to_sentence_into(&mut out)?;
        Ok(out)
    }

    /// Re-encode this frame into `out`, clearing any previous contents.
    pub fn to_sentence_into(&self, out: &mut String) -> Result<(), crate::EncodeError> {
        let Some(tag) = self.tag_block else {
            return encode_frame_into(
                out,
                self.prefix,
                self.talker,
                self.sentence_type,
                self.fields,
            );
        };
        validate_encode_inputs(self.prefix, self.talker, self.sentence_type, self.fields)?;
        if let Some(c) = invalid_tag_character(tag) {
            return Err(crate::EncodeError::InvalidTagBlockCharacter(c));
        }
        let tag_checksum = xor_checksum(tag.as_bytes());
        let fields_len: usize = self.fields.iter().map(|f| f.len() + 1).sum();
        let cap = 5 + tag.len() + 1 + self.talker.len() + self.sentence_type.len() + fields_len + 5;
        out.clear();
        out.reserve(cap);
        out.push('\\');
        out.push_str(tag);
        out.push('*');
        push_hex_upper(out, tag_checksum);
        out.push('\\');
        write_frame_into(
            out,
            self.prefix,
            self.talker,
            self.sentence_type,
            self.fields,
        );
        Ok(())
    }
}

impl<'a> NmeaFrame<'a> {
    /// Borrow this frame as a lightweight [`NmeaFrameRef`].
    #[inline]
    pub fn as_ref(&self) -> NmeaFrameRef<'a, '_> {
        NmeaFrameRef {
            prefix: self.prefix,
            talker: self.talker,
            sentence_type: self.sentence_type,
            fields: &self.fields,
            tag_block: self.tag_block,
        }
    }

    /// Re-encode this frame with its address, fields and optional tag block.
    ///
    /// Recomputes checksums (including the tag checksum) and appends CRLF. This
    /// preserves envelope data for unknown sentences, not the original bytes.
    /// Keep the original input for byte-for-byte forwarding. Fields accepted by
    /// the permissive parser may still be rejected by [`encode_frame`].
    ///
    /// Tags must exclude their checksum and cannot contain non-ASCII characters,
    /// controls, `\\` or `*`. Commas separating tag attributes are allowed.
    ///
    /// ```
    /// use nmea_0183_rs::parse_frame;
    /// let frame = parse_frame("\\s:receiver\\!AIXYZ,1,,3")?;
    /// let output = frame.to_sentence()?;
    /// assert_eq!(parse_frame(&output)?, frame);
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    pub fn to_sentence(&self) -> Result<String, crate::EncodeError> {
        self.as_ref().to_sentence()
    }
}

pub(crate) fn invalid_tag_character(tag: &str) -> Option<char> {
    tag.chars()
        .find(|c| !c.is_ascii() || c.is_ascii_control() || matches!(c, '\\' | '*'))
}

/// Parse a raw NMEA 0183 line using device-compatible framing rules.
///
/// Handles both `$` (instrument) and `!` (AIS) sentences.
/// Strips optional IEC 61162-450 tag blocks (`\...\` prefix).
/// Validates XOR checksum when present.
///
/// This permissive API accepts a missing checksum, missing CRLF terminator,
/// lowercase checksum digits, and non-canonical addresses. Use
/// [`crate::parse_frame_strict`] when the complete wire sentence must satisfy
/// the strict frame envelope.
///
/// Data fields must contain only ASCII characters. ASCII controls and `^HH`
/// escape sequences keep their compatible behavior; escapes are not decoded.
/// Non-ASCII whitespace at the end of a field is rejected even without a
/// checksum. Existing tag, checksum and address errors take precedence over
/// [`FrameError::NonAsciiData`]. Tag block content is outside this ASCII check.
///
/// Proprietary sentences (address starting with `P`) are detected
/// automatically: `talker` will be `""` and `sentence_type` will
/// contain the full address (e.g. `"PASHR"`, `"PSKPDPT"`).
///
/// Note: a `*` anywhere in the line is treated as the checksum delimiter (the
/// last one wins). Free text containing `*` (e.g. TXT payloads) therefore
/// requires a valid trailing checksum; without one the frame is rejected with
/// [`FrameError::MalformedChecksum`].
///
/// # Examples
///
/// ```
/// use nmea_0183_rs::parse_frame;
///
/// let frame = parse_frame("$WIMWD,270.0,T,268.5,M,12.4,N,6.4,M*63").unwrap();
/// assert_eq!(frame.prefix, '$');
/// assert_eq!(frame.talker, "WI");
/// assert_eq!(frame.sentence_type, "MWD");
/// assert_eq!(frame.fields.len(), 8);
/// ```
pub fn parse_frame(line: &str) -> Result<NmeaFrame<'_>, FrameError> {
    let parsed = parse_frame_parts(line)?;
    let fields = match parsed.fields_str {
        Some(fields_str) => split_fields_preallocated(fields_str),
        None => Vec::new(),
    };
    Ok(NmeaFrame {
        prefix: parsed.prefix,
        talker: parsed.talker,
        sentence_type: parsed.sentence_type,
        fields,
        tag_block: parsed.tag_block,
    })
}

/// Parse a raw NMEA 0183 line into a caller-provided field buffer without allocating.
///
/// Clears `fields` before populating it. Reusing `fields` across calls avoids
/// per-sentence `Vec` heap allocations in high-throughput parsing loops.
pub fn parse_frame_into<'a, 'b>(
    line: &'a str,
    fields: &'b mut Vec<&'a str>,
) -> Result<NmeaFrameRef<'a, 'b>, FrameError> {
    let parsed = parse_frame_parts(line)?;
    fields.clear();
    if let Some(fields_str) = parsed.fields_str {
        split_fields_into(fields_str, fields);
    }
    Ok(NmeaFrameRef {
        prefix: parsed.prefix,
        talker: parsed.talker,
        sentence_type: parsed.sentence_type,
        fields: fields.as_slice(),
        tag_block: parsed.tag_block,
    })
}

struct ParsedFrameParts<'a> {
    prefix: char,
    talker: &'a str,
    sentence_type: &'a str,
    fields_str: Option<&'a str>,
    tag_block: Option<&'a str>,
}

fn parse_frame_parts(line: &str) -> Result<ParsedFrameParts<'_>, FrameError> {
    let trimmed_end = line.trim_end();
    let trailing_whitespace = &line[trimmed_end.len()..];
    let line = trimmed_end.trim_start();
    if line.is_empty() {
        return Err(FrameError::Empty);
    }

    // Strip IEC 61162-450 tag block: \tag:val,...*xx\SENTENCE
    let (tag_block, line) = strip_tag_block(line)?;

    // Extract prefix
    let prefix = line.chars().next().ok_or(FrameError::TooShort)?;
    if prefix != '$' && prefix != '!' {
        return Err(FrameError::InvalidPrefix(prefix));
    }

    let after_prefix = &line[1..];

    // Split at checksum delimiter
    let (body, checksum_str) = match after_prefix.rfind('*') {
        Some(pos) => {
            let body = &after_prefix[..pos];
            let cs_str = after_prefix[pos + 1..].trim_end_matches(['\r', '\n']);
            (body, Some(cs_str))
        }
        None => (after_prefix.trim_end_matches(['\r', '\n']), None),
    };

    // Validate checksum if present, fusing ASCII detection into the same pass.
    let body_all_ascii = if let Some(cs_str) = checksum_str {
        let expected = parse_hex_u8(cs_str).ok_or(FrameError::MalformedChecksum)?;
        let (computed, or_mask) = body
            .as_bytes()
            .iter()
            .fold((0u8, 0u8), |(xor, or), &b| (xor ^ b, or | b));
        if expected != computed {
            return Err(FrameError::BadChecksum { expected, computed });
        }
        or_mask < 0x80
    } else {
        false
    };

    // Find the first comma to determine where the address field ends
    let addr_end = body
        .as_bytes()
        .iter()
        .position(|&b| b == b',')
        .unwrap_or(body.len());
    let addr = &body[..addr_end];

    if addr.len() < 3 || (addr.starts_with('P') && addr.len() < 4) {
        return Err(FrameError::TooShort);
    }

    // Address is ASCII by spec; guard the byte-index slices below against
    // multi-byte UTF-8 that would otherwise panic on a non-char-boundary.
    if !body_all_ascii && !addr.is_ascii() {
        return Err(FrameError::NonAsciiAddress);
    }

    // Proprietary sentences: address starts with 'P' (reserved per NMEA 0183).
    // Standard sentences: first 2 chars = talker, last 3 chars = sentence type.
    let (talker, sentence_type) = if addr.starts_with('P') {
        ("", addr)
    } else {
        (&addr[..addr.len() - 3], &addr[addr.len() - 3..])
    };

    // Split remaining fields by comma
    let has_fields = addr_end < body.len();
    let fields_str = if has_fields {
        Some(&body[addr_end + 1..])
    } else {
        None
    };

    // Without a checksum, trim may have hidden Unicode whitespace in the last field.
    if (!body_all_ascii && fields_str.is_some_and(|s| !s.is_ascii()))
        || (checksum_str.is_none() && has_fields && !trailing_whitespace.is_ascii())
    {
        return Err(FrameError::NonAsciiData);
    }

    Ok(ParsedFrameParts {
        prefix,
        talker,
        sentence_type,
        fields_str,
        tag_block,
    })
}

/// Encode fields into a valid NMEA 0183 sentence string.
///
/// Computes the XOR checksum and appends `*XX\r\n`.
///
/// Returns an [`EncodeError`](crate::EncodeError) when the prefix is not `$`/`!`,
/// the address contains non-alphanumeric ASCII characters, the sentence type is
/// empty, the combined address is too short for [`parse_frame`], or a field
/// contains `,`, `*`, `\r`, `\n`, or a non-ASCII character.
/// Non-ASCII addresses are also rejected. An empty talker is allowed; the only
/// non-alphanumeric address exception is the `**` talker in `!**TTD`.
///
/// # Examples
///
/// ```
/// use nmea_0183_rs::encode_frame;
///
/// let sentence = encode_frame('$', "WI", "MWD", &["270.0", "T", "268.5", "M", "12.4", "N", "6.4", "M"]).expect("valid");
/// assert!(sentence.starts_with("$WIMWD,"));
/// assert!(sentence.ends_with("\r\n"));
/// ```
pub fn encode_frame(
    prefix: char,
    talker: &str,
    sentence_type: &str,
    fields: &[&str],
) -> Result<String, crate::EncodeError> {
    let mut out = String::new();
    encode_frame_into(&mut out, prefix, talker, sentence_type, fields)?;
    Ok(out)
}

/// Encode fields into a caller-provided `String` buffer without allocating when reused.
///
/// Clears `out` before writing the complete NMEA 0183 sentence with checksum and `\r\n`.
pub fn encode_frame_into(
    out: &mut String,
    prefix: char,
    talker: &str,
    sentence_type: &str,
    fields: &[&str],
) -> Result<(), crate::EncodeError> {
    validate_encode_inputs(prefix, talker, sentence_type, fields)?;
    let fields_len: usize = fields.iter().map(|f| f.len() + 1).sum();
    let needed = 1 + talker.len() + sentence_type.len() + fields_len + 5;
    out.clear();
    out.reserve(needed);
    write_frame_into(out, prefix, talker, sentence_type, fields);
    Ok(())
}

pub(crate) fn validate_encode_address(
    prefix: char,
    talker: &str,
    sentence_type: &str,
) -> Result<(), crate::EncodeError> {
    if prefix != '$' && prefix != '!' {
        return Err(crate::EncodeError::InvalidPrefix(prefix));
    }
    if !talker.is_ascii() || !sentence_type.is_ascii() {
        return Err(crate::EncodeError::NonAsciiAddress);
    }
    if sentence_type.is_empty() {
        return Err(crate::EncodeError::EmptySentenceType);
    }
    if !(prefix == '!' && talker == "**" && sentence_type == "TTD") {
        if let Some(c) = talker
            .bytes()
            .chain(sentence_type.bytes())
            .find(|b| !b.is_ascii_alphanumeric())
        {
            return Err(crate::EncodeError::InvalidAddressCharacter(char::from(c)));
        }
    }
    let addr_len = talker.len() + sentence_type.len();
    let starts_with_p = talker
        .as_bytes()
        .first()
        .or_else(|| sentence_type.as_bytes().first())
        == Some(&b'P');
    if addr_len < 3 || (starts_with_p && addr_len < 4) {
        return Err(crate::EncodeError::InvalidAddressLength { actual: addr_len });
    }
    Ok(())
}

fn validate_encode_inputs(
    prefix: char,
    talker: &str,
    sentence_type: &str,
    fields: &[&str],
) -> Result<(), crate::EncodeError> {
    validate_encode_address(prefix, talker, sentence_type)?;
    for field in fields {
        validate_field(field)?;
    }
    Ok(())
}

fn write_frame_into(
    out: &mut String,
    prefix: char,
    talker: &str,
    sentence_type: &str,
    fields: &[&str],
) {
    out.push(prefix);
    let body_start = out.len();
    out.push_str(talker);
    out.push_str(sentence_type);
    for field in fields {
        out.push(',');
        out.push_str(field);
    }
    let checksum = xor_checksum(&out.as_bytes()[body_start..]);
    out.push('*');
    push_hex_upper(out, checksum);
    out.push_str("\r\n");
}

#[inline]
pub(crate) fn xor_checksum(bytes: &[u8]) -> u8 {
    bytes.iter().fold(0u8, |acc, &b| acc ^ b)
}

#[inline]
pub(crate) fn push_hex_upper(out: &mut String, byte: u8) {
    const HEX: &[u8; 16] = b"0123456789ABCDEF";
    out.push(char::from(HEX[usize::from(byte >> 4)]));
    out.push(char::from(HEX[usize::from(byte & 0x0f)]));
}

#[inline]
pub(crate) fn parse_hex_u8(s: &str) -> Option<u8> {
    let [hi, lo] = *s.as_bytes() else {
        return None;
    };
    Some((hex_nibble(hi)? << 4) | hex_nibble(lo)?)
}

#[inline]
fn hex_nibble(b: u8) -> Option<u8> {
    match b {
        b'0'..=b'9' => Some(b - b'0'),
        b'A'..=b'F' => Some(b - b'A' + 10),
        b'a'..=b'f' => Some(b - b'a' + 10),
        _ => None,
    }
}

pub(crate) fn split_fields_preallocated(fields_str: &str) -> Vec<&str> {
    let comma_count = fields_str.as_bytes().iter().filter(|&&b| b == b',').count();
    let mut fields = Vec::with_capacity(comma_count + 1);
    fields.extend(fields_str.split(','));
    fields
}

pub(crate) fn split_fields_into<'a>(fields_str: &'a str, fields: &mut Vec<&'a str>) {
    if fields.capacity() == 0 {
        let comma_count = fields_str.as_bytes().iter().filter(|&&b| b == b',').count();
        fields.reserve(comma_count + 1);
    }
    fields.extend(fields_str.split(','));
}

/// Validate a single NMEA field before it is placed on the wire.
pub(crate) fn validate_field(field: &str) -> Result<(), crate::EncodeError> {
    if field
        .as_bytes()
        .iter()
        .any(|&b| !b.is_ascii() || matches!(b, b',' | b'*' | b'\r' | b'\n'))
    {
        if let Some(c) = field
            .chars()
            .find(|&c| !c.is_ascii() || matches!(c, ',' | '*' | '\r' | '\n'))
        {
            return Err(crate::EncodeError::InvalidFieldCharacter(c));
        }
    }
    Ok(())
}

/// Validate a tag block's optional `*HH` checksum and return its content without checksum.
pub(crate) fn validate_tag_checksum(tag: &str) -> Result<&str, FrameError> {
    let (content, checksum) = match tag.find('*') {
        Some(pos) => (&tag[..pos], Some(&tag[pos + 1..])),
        None => (tag, None),
    };
    if let Some(checksum) = checksum {
        let expected = parse_hex_u8(checksum).ok_or(FrameError::MalformedTagBlock)?;
        let computed = xor_checksum(content.as_bytes());
        if expected != computed {
            return Err(FrameError::BadTagChecksum { expected, computed });
        }
    }
    Ok(content)
}

/// Strip an optional IEC 61162-450 tag block from the beginning of the line.
/// Returns `(Option<tag_block_content>, remaining_line)`.
///
/// When the tag block carries a checksum (`\tags*hh\`), it is validated (XOR
/// over the content before `*`, same algorithm as the sentence checksum) and
/// the exposed content excludes the `*hh` suffix. A tag block without a
/// checksum is accepted as-is (the checksum is optional per IEC 61162-450).
fn strip_tag_block(line: &str) -> Result<(Option<&str>, &str), FrameError> {
    if let Some(rest) = line.strip_prefix('\\') {
        match rest.find('\\') {
            Some(close) => {
                let tag = &rest[..close];
                let remaining = &rest[close + 1..];
                let content = validate_tag_checksum(tag)?;
                Ok((Some(content), remaining))
            }
            None => Err(FrameError::MalformedTagBlock),
        }
    } else {
        Ok((None, line))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ais_multi_fragment_signalk() {
        let frame1 = parse_frame(
            "!AIVDM,2,1,0,A,53brRt4000010SG700iE@LE8@Tp4000000000153P615t0Ht0SCkjH4jC1C,0*25",
        )
        .expect("AIS fragment 1");
        assert_eq!(frame1.prefix, '!');
        assert_eq!(frame1.sentence_type, "VDM");
        assert_eq!(frame1.fields[1], "1"); // fragment number
    }

    #[test]
    fn apb_fixture_signalk() {
        let frame =
            parse_frame("$GPAPB,A,A,0.10,R,N,V,V,011,M,DEST,011,M,011,M*3C").expect("valid APB");
        assert_eq!(frame.sentence_type, "APB");
        assert_eq!(frame.fields[9], "DEST");
    }

    #[test]
    fn dbt_sounder_gpsd() {
        let frame =
            parse_frame("$SDDBT,7.7,f,2.3,M,1.3,F*05").expect("valid DBT from GPSD sounder.log");
        assert_eq!(frame.sentence_type, "DBT");
        assert_eq!(frame.fields[2], "2.3"); // meters
    }

    #[test]
    fn dpt_fixtures_signalk() {
        let fixtures = [
            ("$IIDPT,4.1,0.0*45", "4.1", "0.0"),
            ("$IIDPT,4.1,1.0*44", "4.1", "1.0"),
            ("$IIDPT,4.1,-1.0*69", "4.1", "-1.0"),
        ];
        for (fix, depth, offset) in &fixtures {
            let frame = parse_frame(fix).unwrap_or_else(|e| panic!("failed to parse {fix}: {e}"));
            assert_eq!(frame.sentence_type, "DPT");
            assert_eq!(frame.fields[0], *depth);
            assert_eq!(frame.fields[1], *offset);
        }
    }

    #[test]
    fn dpt_humminbird_gpsd() {
        let frame = parse_frame("$INDPT,2.2,0.0*47").expect("valid DPT from GPSD humminbird");
        assert_eq!(frame.talker, "IN");
        assert_eq!(frame.sentence_type, "DPT");
    }

    #[test]
    fn encode_no_fields() {
        let result = encode_frame('$', "GP", "RMC", &[]).expect("encode");
        assert!(result.starts_with("$GPRMC*"));
    }

    #[test]
    fn encode_simple_sentence() {
        let result = encode_frame(
            '$',
            "WI",
            "MWD",
            &["270.0", "T", "268.5", "M", "12.4", "N", "6.4", "M"],
        )
        .expect("encode");
        assert!(result.starts_with("$WIMWD,270.0,T,268.5,M,12.4,N,6.4,M*"));
        assert!(result.ends_with("\r\n"));
        // Verify checksum is valid by re-parsing
        let frame = parse_frame(result.trim()).expect("encoded sentence should be parseable");
        assert_eq!(frame.sentence_type, "MWD");
    }

    #[test]
    fn encode_with_empty_fields() {
        let result = encode_frame(
            '$',
            "GP",
            "APB",
            &["", "", "", "", "", "", "", "", "", "", "", "", "", ""],
        )
        .expect("encode");
        let frame = parse_frame(result.trim()).expect("should re-parse");
        assert_eq!(frame.sentence_type, "APB");
        assert!(frame.fields.iter().all(|f| f.is_empty()));
    }

    #[test]
    fn encode_frame_rejects_invalid_prefix() {
        assert_eq!(
            encode_frame('X', "GP", "RMC", &[]),
            Err(crate::EncodeError::InvalidPrefix('X'))
        );
    }

    #[test]
    fn encode_frame_rejects_non_ascii_address() {
        assert_eq!(
            encode_frame('$', "G\u{e9}", "RMC", &["1"]),
            Err(crate::EncodeError::NonAsciiAddress)
        );
    }

    #[test]
    fn encode_frame_rejects_empty_sentence_type() {
        assert_eq!(
            encode_frame('$', "GP", "", &[]),
            Err(crate::EncodeError::EmptySentenceType)
        );
    }

    #[test]
    fn encode_frame_rejects_bad_field_characters() {
        assert_eq!(
            encode_frame('$', "GP", "TXT", &["a,b"]),
            Err(crate::EncodeError::InvalidFieldCharacter(','))
        );
        assert_eq!(
            encode_frame('$', "GP", "TXT", &["a\rb"]),
            Err(crate::EncodeError::InvalidFieldCharacter('\r'))
        );
        assert!(matches!(
            encode_frame('$', "GP", "TXT", &["\u{b0}"]),
            Err(crate::EncodeError::InvalidFieldCharacter(_))
        ));
    }

    #[test]
    fn encode_frame_roundtrips_valid_input() {
        let s = encode_frame('$', "WI", "MWD", &["270.0", "T"]).expect("encode");
        let frame = parse_frame(s.trim()).expect("re-parse");
        assert_eq!(frame.talker, "WI");
        assert_eq!(frame.sentence_type, "MWD");
        assert_eq!(frame.fields, vec!["270.0", "T"]);
    }

    #[test]
    fn error_bad_checksum() {
        assert!(matches!(
            parse_frame("$GPRMC,175957.917,A*FF"),
            Err(FrameError::BadChecksum { .. })
        ));
    }

    #[test]
    fn error_empty_input() {
        assert_eq!(parse_frame(""), Err(FrameError::Empty));
        assert_eq!(parse_frame("   "), Err(FrameError::Empty));
    }

    #[test]
    fn error_invalid_prefix() {
        assert!(matches!(
            parse_frame("GPRMC,175957.917,A*00"),
            Err(FrameError::InvalidPrefix('G'))
        ));
    }

    #[test]
    fn error_malformed_tag_block() {
        assert_eq!(
            parse_frame("\\s:FooBar$GPRMC,175957.917,A*00"),
            Err(FrameError::MalformedTagBlock)
        );
    }

    #[test]
    fn error_too_short() {
        assert_eq!(parse_frame("$GP*17"), Err(FrameError::TooShort));
    }

    #[test]
    fn fieldless_proprietary_address_accepted() {
        let frame = parse_frame("$PABC*10").expect("valid field-less proprietary");
        assert_eq!(frame.talker, "");
        assert_eq!(frame.sentence_type, "PABC");
        assert!(frame.fields.is_empty());
    }

    #[test]
    fn fieldless_talkerless_standard_accepted() {
        let frame = parse_frame("$RMC*5C").expect("valid field-less talkerless");
        assert_eq!(frame.talker, "");
        assert_eq!(frame.sentence_type, "RMC");
    }

    #[test]
    fn non_ascii_address_returns_err_not_panic() {
        // Multi-byte UTF-8 in the address field must not panic the byte-index slice.
        assert_eq!(parse_frame("$é12,foo"), Err(FrameError::NonAsciiAddress));
        assert_eq!(parse_frame("$Aé,1,2"), Err(FrameError::NonAsciiAddress));
    }

    #[test]
    fn hdg_fixtures_signalk() {
        let frame = parse_frame("$INHDG,180,5,W,10,W*6D").expect("valid HDG");
        assert_eq!(frame.sentence_type, "HDG");
        assert_eq!(frame.fields[0], "180");
        assert_eq!(frame.fields[1], "5");
        assert_eq!(frame.fields[2], "W");
    }

    #[test]
    fn hdt_saab_gpsd() {
        let frame = parse_frame("$HEHDT,4.0,T*2B").expect("valid HDT from GPSD saab-r4");
        assert_eq!(frame.talker, "HE");
        assert_eq!(frame.sentence_type, "HDT");
    }

    #[test]
    fn mtw_humminbird_gpsd() {
        let frame = parse_frame("$INMTW,17.9,C*1B").expect("valid MTW from GPSD humminbird");
        assert_eq!(frame.sentence_type, "MTW");
        assert_eq!(frame.fields[0], "17.9");
    }

    #[test]
    fn mwd_fixtures_signalk() {
        // From SignalK test suite
        let fixtures = [
            "$IIMWD,,,046.,M,10.1,N,05.2,M*0B",
            "$IIMWD,046.,T,046.,M,10.1,N,,*17",
            "$IIMWD,046.,T,,,,,5.2,M*72",
        ];
        for fix in &fixtures {
            let frame = parse_frame(fix).unwrap_or_else(|e| panic!("failed to parse {fix}: {e}"));
            assert_eq!(frame.sentence_type, "MWD");
        }
    }

    #[test]
    fn parse_ais_sentence() {
        let frame =
            parse_frame("!AIVDM,1,1,,A,13u@Dt002s000000000000000000,0*60").expect("valid frame");
        assert_eq!(frame.prefix, '!');
        assert_eq!(frame.talker, "AI");
        assert_eq!(frame.sentence_type, "VDM");
        assert_eq!(frame.fields[0], "1");
    }

    #[test]
    fn parse_depth_sentence() {
        let frame = parse_frame("$SDDBT,7.7,f,2.3,M,1.3,F*05").expect("valid frame");
        assert_eq!(frame.talker, "SD");
        assert_eq!(frame.sentence_type, "DBT");
        assert_eq!(frame.fields[2], "2.3");
    }

    #[test]
    fn parse_empty_fields() {
        let frame = parse_frame("$GPAPB,,,,,,,,,,,,,,*44").expect("valid frame");
        assert_eq!(frame.sentence_type, "APB");
        assert!(frame.fields.iter().all(|f| f.is_empty()));
    }

    #[test]
    fn parse_multi_constellation_talker() {
        // GN = multi-constellation GNSS
        let frame =
            parse_frame("$GNRMC,175957.917,A,3857.1234,N,07705.1234,W,0.0,0.0,010100,,,A*69")
                .expect("valid frame");
        assert_eq!(frame.talker, "GN");
        assert_eq!(frame.sentence_type, "RMC");
    }

    #[test]
    fn parse_no_checksum_accepted() {
        let result = parse_frame("$GPRMC,175957.917,A,3857.1234,N,07705.1234,W,0.0,0.0,010100,,,A");
        assert!(result.is_ok());
    }

    #[test]
    fn parse_standard_nmea_sentence() {
        let frame =
            parse_frame("$GPRMC,175957.917,A,3857.1234,N,07705.1234,W,0.0,0.0,010100,,,A*77")
                .expect("valid frame");
        assert_eq!(frame.prefix, '$');
        assert_eq!(frame.talker, "GP");
        assert_eq!(frame.sentence_type, "RMC");
        assert_eq!(frame.fields[0], "175957.917");
        assert_eq!(frame.fields[1], "A");
        assert_eq!(frame.tag_block, None);
    }

    #[test]
    fn parse_wind_sentence() {
        let frame = parse_frame("$WIMWD,270.0,T,268.5,M,12.4,N,6.4,M*63").expect("valid frame");
        assert_eq!(frame.talker, "WI");
        assert_eq!(frame.sentence_type, "MWD");
        assert_eq!(frame.fields.len(), 8);
        assert_eq!(frame.fields[0], "270.0");
        assert_eq!(frame.fields[1], "T");
    }

    #[test]
    fn parse_with_tag_block() {
        let content = "s:FooBar,c:1234567890";
        let checksum = content.bytes().fold(0u8, |acc, byte| acc ^ byte);
        let line = format!(
            "\\{content}*{checksum:02X}\\$GPRMC,175957.917,A,3857.1234,N,07705.1234,W,0.0,0.0,010100,,,A*77"
        );
        let frame = parse_frame(&line).expect("valid frame");
        assert_eq!(frame.tag_block, Some(content));
        assert_eq!(frame.prefix, '$');
        assert_eq!(frame.sentence_type, "RMC");
    }

    #[test]
    fn single_trailing_comma_is_one_empty_field() {
        // "$GPABC," (address + one trailing comma) is ONE empty field, not zero.
        let f = parse_frame("$GPABC,*7B").expect("valid");
        assert_eq!(f.fields, vec![""]);
    }

    #[test]
    fn short_proprietary_address_rejected() {
        assert_eq!(parse_frame("$PAB*53"), Err(FrameError::TooShort));
    }

    #[test]
    fn tag_block_bad_checksum_rejected() {
        let content = "s:FooBar";
        let checksum = content.bytes().fold(0u8, |acc, b| acc ^ b) ^ 0xFF;
        let line = format!("\\{content}*{checksum:02X}\\$GPRMC,175957.917,A");
        assert!(matches!(
            parse_frame(&line),
            Err(FrameError::BadTagChecksum { .. })
        ));
    }

    #[test]
    fn tag_block_malformed_checksum_rejected() {
        assert_eq!(
            parse_frame("\\s:FooBar*xx\\$GPRMC,175957.917,A"),
            Err(FrameError::MalformedTagBlock)
        );
        assert_eq!(
            parse_frame("\\s:FooBar*1\\$GPRMC,175957.917,A"),
            Err(FrameError::MalformedTagBlock)
        );
    }

    #[test]
    fn tag_block_valid_checksum_accepted_and_stripped() {
        let content = "s:FooBar,c:1234567890";
        let checksum = content.bytes().fold(0u8, |acc, b| acc ^ b);
        let line = format!(
            "\\{content}*{checksum:02X}\\$GPRMC,175957.917,A,3857.1234,N,07705.1234,W,0.0,0.0,010100,,,A*77"
        );
        let frame = parse_frame(&line).expect("valid tag block checksum");
        assert_eq!(frame.tag_block, Some(content));
    }

    #[test]
    fn tag_block_without_checksum_accepted() {
        let frame = parse_frame("\\s:FooBar\\$GPRMC,175957.917,A").expect("no tag checksum");
        assert_eq!(frame.tag_block, Some("s:FooBar"));
    }

    #[test]
    fn tag_block_without_sentence_is_too_short() {
        assert_eq!(parse_frame("\\s:foo\\"), Err(FrameError::TooShort));
        assert_eq!(parse_frame(""), Err(FrameError::Empty));
        assert_eq!(parse_frame("   "), Err(FrameError::Empty));
    }

    #[test]
    fn checksum_format_strictness() {
        // Malformed checksum FORMATS are rejected (length/sign), regardless of XOR value.
        assert_eq!(
            parse_frame("$GPRMC,A*+1F"),
            Err(FrameError::MalformedChecksum)
        );
        assert_eq!(
            parse_frame("$GPRMC,A*A"),
            Err(FrameError::MalformedChecksum)
        );
        assert_eq!(
            parse_frame("$GPRMC,A*1FA"),
            Err(FrameError::MalformedChecksum)
        );
        // Lowercase 2-digit hex is still accepted (real devices emit it).
        let lower = "$GNRMC,103607.00,A,5327.03942,N,10214.42462,W,0.046,,060321,,,A,V*0e";
        let upper = "$GNRMC,103607.00,A,5327.03942,N,10214.42462,W,0.046,,060321,,,A,V*0E";
        assert!(parse_frame(lower).is_ok(), "lowercase *0e must parse");
        assert!(parse_frame(upper).is_ok(), "uppercase *0E must parse");
    }

    #[test]
    fn rot_saab_gpsd() {
        let frame = parse_frame("$HEROT,0.0,A*2B").expect("valid ROT from GPSD saab-r4");
        assert_eq!(frame.sentence_type, "ROT");
    }

    #[test]
    fn roundtrip_parse_encode_parse() {
        let original = "$WIMWD,270.0,T,268.5,M,12.4,N,6.4,M*63";
        let frame1 = parse_frame(original).expect("parse original");
        let encoded = encode_frame(
            frame1.prefix,
            frame1.talker,
            frame1.sentence_type,
            &frame1.fields,
        )
        .expect("encode");
        let frame2 = parse_frame(encoded.trim()).expect("parse re-encoded");
        assert_eq!(frame1.talker, frame2.talker);
        assert_eq!(frame1.sentence_type, frame2.sentence_type);
        assert_eq!(frame1.fields, frame2.fields);
    }

    #[test]
    fn parse_frame_into_and_encode_frame_into_reuse_buffers() {
        let mut fields = Vec::with_capacity(16);
        let mut out = String::with_capacity(82);

        for line in [
            "$WIMWD,270.0,T,268.5,M,12.4,N,6.4,M*63\r\n",
            "$IIDPT,4.1,0.0*45\r\n",
            "\\s:rx*43\\$IIDPT,4.1,0.0*45\r\n",
        ] {
            let owned = parse_frame(line).expect("owned parse");
            let borrowed = parse_frame_into(line, &mut fields).expect("borrowed parse");
            assert_eq!(borrowed, owned.as_ref());

            borrowed.to_sentence_into(&mut out).expect("encode_into");
            assert_eq!(out, owned.to_sentence().expect("owned encode"));
        }
    }
}
