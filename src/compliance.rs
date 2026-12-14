//! Strict validation for complete NMEA 0183 wire sentences.
//!
//! The permissive frame parser accepts common device deviations.
//! This module validates the complete standards envelope for stricter consumers.

use crate::frame::{
    invalid_tag_character, parse_hex_u8, split_fields_into, split_fields_preallocated,
    validate_tag_checksum,
};
use crate::{EncodeError, FrameError, NmeaFrame, NmeaFrameRef};

/// Maximum NMEA 0183 sentence length, including the leading delimiter and CRLF.
pub const MAX_SENTENCE_LEN: usize = 82;

/// Errors reported by strict sentence validation.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ComplianceError {
    /// The permissive frame parser rejected the sentence or its tag block.
    Frame(FrameError),
    /// The sentence does not end with the required CRLF pair.
    MissingTerminator,
    /// The sentence exceeds the NMEA 0183 wire-length limit.
    SentenceTooLong { actual: usize, maximum: usize },
    /// No checksum delimiter and value are present.
    MissingChecksum,
    /// The checksum contains lowercase hexadecimal digits.
    LowercaseChecksum,
    /// The sentence does not begin with `$` or `!`.
    InvalidPrefix(char),
    /// The address has an invalid number of bytes.
    InvalidAddressLength { actual: usize },
    /// The address contains a character outside `[A-Z0-9]`.
    InvalidAddressCharacter(char),
    /// A data field contains a character that is not permitted on the wire.
    InvalidDataCharacter(char),
    /// A tag block contains a non-ASCII character, control, `\\` or `*`.
    InvalidTagBlockCharacter(char),
    /// A `^HH` escaped character is incomplete or is not uppercase hexadecimal.
    MalformedEscape { offset: usize },
}

impl core::fmt::Display for ComplianceError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::Frame(error) => write!(f, "invalid frame: {error}"),
            Self::MissingTerminator => write!(f, "sentence must end with CRLF"),
            Self::SentenceTooLong { actual, maximum } => {
                write!(f, "sentence is {actual} bytes; maximum is {maximum}")
            }
            Self::MissingChecksum => write!(f, "sentence checksum is required"),
            Self::LowercaseChecksum => {
                write!(f, "sentence checksum must use uppercase hexadecimal")
            }
            Self::InvalidPrefix(prefix) => {
                write!(f, "invalid prefix '{prefix}', expected '$' or '!'")
            }
            Self::InvalidAddressLength { actual } => {
                write!(f, "invalid address length: {actual} bytes")
            }
            Self::InvalidAddressCharacter(character) => {
                write!(f, "address contains invalid character {character:?}")
            }
            Self::InvalidDataCharacter(character) => {
                write!(f, "data contains invalid character {character:?}")
            }
            Self::InvalidTagBlockCharacter(character) => {
                write!(f, "tag block contains invalid character {character:?}")
            }
            Self::MalformedEscape { offset } => {
                write!(f, "malformed ^HH escape at byte offset {offset}")
            }
        }
    }
}

impl std::error::Error for ComplianceError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Frame(error) => Some(error),
            _ => None,
        }
    }
}

impl From<FrameError> for ComplianceError {
    fn from(error: FrameError) -> Self {
        Self::Frame(error)
    }
}

/// Errors returned while building and strictly validating an encoded sentence.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StrictEncodeError {
    /// The permissive encoder rejected an address or field.
    Encode(EncodeError),
    /// The encoded sentence violates a strict wire rule.
    Compliance(ComplianceError),
}

impl core::fmt::Display for StrictEncodeError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::Encode(error) => write!(f, "encoding failed: {error}"),
            Self::Compliance(error) => write!(f, "strict validation failed: {error}"),
        }
    }
}

impl std::error::Error for StrictEncodeError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Encode(error) => Some(error),
            Self::Compliance(error) => Some(error),
        }
    }
}

impl From<EncodeError> for StrictEncodeError {
    fn from(error: EncodeError) -> Self {
        Self::Encode(error)
    }
}

impl From<ComplianceError> for StrictEncodeError {
    fn from(error: ComplianceError) -> Self {
        Self::Compliance(error)
    }
}

/// Validate a complete NMEA 0183 sentence using the strict wire rules.
pub fn validate_sentence(input: &str) -> Result<(), ComplianceError> {
    validate_strict_parts(input).map(|_| ())
}

/// Encode a sentence and require the resulting wire representation to satisfy
/// the strict frame rules.
pub fn encode_frame_strict(
    prefix: char,
    talker: &str,
    sentence_type: &str,
    fields: &[&str],
) -> Result<String, StrictEncodeError> {
    let mut out = String::new();
    encode_frame_strict_into(&mut out, prefix, talker, sentence_type, fields)?;
    Ok(out)
}

/// Encode a sentence into a caller-provided `String` buffer and require the
/// resulting wire representation to satisfy the strict frame rules.
pub fn encode_frame_strict_into(
    out: &mut String,
    prefix: char,
    talker: &str,
    sentence_type: &str,
    fields: &[&str],
) -> Result<(), StrictEncodeError> {
    crate::encode_frame_into(out, prefix, talker, sentence_type, fields)?;
    validate_sentence(out)?;
    Ok(())
}

/// Parse a complete sentence only when it satisfies the strict wire rules.
pub fn parse_frame_strict(input: &str) -> Result<NmeaFrame<'_>, ComplianceError> {
    let parts = validate_strict_parts(input)?;
    let (talker, sentence_type) = if parts.address.starts_with('P') {
        ("", parts.address)
    } else {
        (
            &parts.address[..parts.address.len() - 3],
            &parts.address[parts.address.len() - 3..],
        )
    };
    let fields = match parts.data {
        Some(data) => split_fields_preallocated(data),
        None => Vec::new(),
    };
    Ok(NmeaFrame {
        prefix: parts.prefix,
        talker,
        sentence_type,
        fields,
        tag_block: parts.tag_block,
    })
}

/// Parse a complete sentence into a caller-provided field buffer only when it
/// satisfies the strict wire rules.
pub fn parse_frame_strict_into<'a, 'b>(
    input: &'a str,
    fields: &'b mut Vec<&'a str>,
) -> Result<NmeaFrameRef<'a, 'b>, ComplianceError> {
    let parts = validate_strict_parts(input)?;
    let (talker, sentence_type) = if parts.address.starts_with('P') {
        ("", parts.address)
    } else {
        (
            &parts.address[..parts.address.len() - 3],
            &parts.address[parts.address.len() - 3..],
        )
    };
    fields.clear();
    if let Some(data) = parts.data {
        split_fields_into(data, fields);
    }
    Ok(NmeaFrameRef {
        prefix: parts.prefix,
        talker,
        sentence_type,
        fields: fields.as_slice(),
        tag_block: parts.tag_block,
    })
}

struct StrictParts<'a> {
    prefix: char,
    address: &'a str,
    data: Option<&'a str>,
    tag_block: Option<&'a str>,
}

fn validate_strict_parts(input: &str) -> Result<StrictParts<'_>, ComplianceError> {
    let (raw_tag, sentence) = split_tag_and_sentence(input)?;
    let (prefix, computed, expected_checksum, address, data) = validate_envelope(sentence)?;

    let tag_block = match raw_tag {
        Some(tag) => Some(validate_tag_checksum(tag)?),
        None => None,
    };

    if expected_checksum != computed {
        return Err(ComplianceError::Frame(FrameError::BadChecksum {
            expected: expected_checksum,
            computed,
        }));
    }

    if let Some(character) = tag_block.and_then(invalid_tag_character) {
        return Err(ComplianceError::InvalidTagBlockCharacter(character));
    }

    Ok(StrictParts {
        prefix,
        address,
        data,
        tag_block,
    })
}

fn split_tag_and_sentence(input: &str) -> Result<(Option<&str>, &str), ComplianceError> {
    let without_terminator = input
        .strip_suffix("\r\n")
        .ok_or(ComplianceError::MissingTerminator)?;

    let (raw_tag, sentence) = if let Some(rest) = without_terminator.strip_prefix('\\') {
        let closing = rest
            .find('\\')
            .ok_or(ComplianceError::Frame(FrameError::MalformedTagBlock))?;
        (Some(&rest[..closing]), &rest[closing + 1..])
    } else {
        (None, without_terminator)
    };

    if sentence.is_empty() {
        return Err(ComplianceError::Frame(FrameError::TooShort));
    }
    Ok((raw_tag, sentence))
}

fn validate_envelope(
    sentence: &str,
) -> Result<(char, u8, u8, &str, Option<&str>), ComplianceError> {
    let actual = sentence.len() + 2;
    if actual > MAX_SENTENCE_LEN {
        return Err(ComplianceError::SentenceTooLong {
            actual,
            maximum: MAX_SENTENCE_LEN,
        });
    }

    let prefix = sentence
        .chars()
        .next()
        .ok_or(ComplianceError::MissingChecksum)?;
    if !matches!(prefix, '$' | '!') {
        return Err(ComplianceError::InvalidPrefix(prefix));
    }

    let star = sentence
        .rfind('*')
        .ok_or(ComplianceError::MissingChecksum)?;
    let checksum = &sentence[star + 1..];
    let expected =
        parse_hex_u8(checksum).ok_or(ComplianceError::Frame(FrameError::MalformedChecksum))?;
    if !checksum
        .bytes()
        .all(|byte| byte.is_ascii_digit() || matches!(byte, b'A'..=b'F'))
    {
        return Err(ComplianceError::LowercaseChecksum);
    }

    let body = &sentence[1..star];
    let (address, data, computed) = validate_address_and_data(body, prefix)?;
    Ok((prefix, computed, expected, address, data))
}

fn validate_address_and_data(
    body: &str,
    prefix: char,
) -> Result<(&str, Option<&str>, u8), ComplianceError> {
    let (address, data) = match body.split_once(',') {
        Some((address, data)) => (address, Some(data)),
        None => (body, None),
    };
    let mut xor = validate_address(address, prefix)?;
    if let Some(data) = data {
        xor ^= b',';
        xor ^= validate_data(data, address.len() + 2)?;
    }
    Ok((address, data, xor))
}

fn validate_address(address: &str, prefix: char) -> Result<u8, ComplianceError> {
    if prefix == '!' && address == "**TTD" {
        return Ok(b'D'); // XOR of "**TTD"
    }
    if !address.is_ascii() {
        let character = address
            .chars()
            .find(|character| !character.is_ascii())
            .unwrap_or('\0');
        return Err(ComplianceError::InvalidAddressCharacter(character));
    }

    if let Some(proprietary) = address.strip_prefix('P') {
        if address.len() < 4 {
            return Err(ComplianceError::InvalidAddressLength {
                actual: address.len(),
            });
        }
        let mut xor = b'P';
        for &byte in &proprietary.as_bytes()[..3] {
            if !byte.is_ascii_uppercase() && !byte.is_ascii_digit() {
                return Err(ComplianceError::InvalidAddressCharacter(char::from(byte)));
            }
            xor ^= byte;
        }
        xor ^= validate_data(&address[4..], 5)?;
        return Ok(xor);
    }

    if address.len() != 5 {
        return Err(ComplianceError::InvalidAddressLength {
            actual: address.len(),
        });
    }
    let mut xor = 0u8;
    for &byte in address.as_bytes() {
        if !byte.is_ascii_uppercase() && !byte.is_ascii_digit() {
            return Err(ComplianceError::InvalidAddressCharacter(char::from(byte)));
        }
        xor ^= byte;
    }
    Ok(xor)
}

/// 0 = invalid, 1 = valid data byte, 2 = '^' escape introducer
const DATA_LUT: [u8; 256] = {
    let mut lut = [0u8; 256];
    let mut i = 0x20usize;
    while i <= 0x7e {
        lut[i] = 1;
        i += 1;
    }
    lut[b'$' as usize] = 0;
    lut[b'!' as usize] = 0;
    lut[b'*' as usize] = 0;
    lut[b'\\' as usize] = 0;
    lut[b'~' as usize] = 0;
    lut[b'^' as usize] = 2;
    lut
};

#[inline]
fn is_upper_hex(byte: u8) -> bool {
    byte.is_ascii_digit() || matches!(byte, b'A'..=b'F')
}

fn validate_data(data: &str, base_offset: usize) -> Result<u8, ComplianceError> {
    let bytes = data.as_bytes();
    let mut index = 0;
    let mut xor = 0u8;
    while index < bytes.len() {
        let byte = bytes[index];
        match DATA_LUT[usize::from(byte)] {
            1 => {
                xor ^= byte;
                index += 1;
            }
            2 => {
                let Some(&[h1, h2]) = bytes.get(index + 1..index + 3) else {
                    return Err(ComplianceError::MalformedEscape {
                        offset: base_offset + index,
                    });
                };
                if !is_upper_hex(h1) || !is_upper_hex(h2) {
                    return Err(ComplianceError::MalformedEscape {
                        offset: base_offset + index,
                    });
                }
                xor ^= byte ^ h1 ^ h2;
                index += 3;
            }
            _ => {
                let character = data[index..].chars().next().unwrap_or(char::from(byte));
                return Err(ComplianceError::InvalidDataCharacter(character));
            }
        }
    }
    Ok(xor)
}
