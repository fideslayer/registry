use axum::http::HeaderMap;
use percent_encoding::percent_decode_str;

use super::super::McpError;
use super::headers::forbidden;

/// Longest display name kept, in characters.
const MAX_DISPLAY_NAME_CHARS: usize = 100;

/// Unicode format characters (general category Cf, Unicode 15.1) as inclusive code point ranges.
/// They include bidi overrides and isolates and zero-width characters, which can disguise a name.
const FORMAT_CHAR_RANGES: [(u32, u32); 21] = [
    (0xAD, 0xAD),
    (0x600, 0x605),
    (0x61C, 0x61C),
    (0x6DD, 0x6DD),
    (0x70F, 0x70F),
    (0x890, 0x891),
    (0x8E2, 0x8E2),
    (0x180E, 0x180E),
    (0x200B, 0x200F),
    (0x202A, 0x202E),
    (0x2060, 0x2064),
    (0x2066, 0x206F),
    (0xFEFF, 0xFEFF),
    (0xFFF9, 0xFFFB),
    (0x110BD, 0x110BD),
    (0x110CD, 0x110CD),
    (0x13430, 0x1343F),
    (0x1BCA0, 0x1BCA3),
    (0x1D173, 0x1D17A),
    (0xE0001, 0xE0001),
    (0xE0020, 0xE007F),
];

/// Control (Cc) and format (Cf) characters, which a display name must not carry.
fn is_hidden_char(ch: char) -> bool {
    ch.is_control()
        || FORMAT_CHAR_RANGES
            .iter()
            .any(|&(low, high)| (low..=high).contains(&u32::from(ch)))
}

/// Decodes a percent-encoded name from the signed context and cleans it as display text.
/// Hidden characters are dropped, the text is trimmed, then capped; empty results are null.
pub(super) fn decode_display_name(encoded: &str) -> Option<String> {
    let decoded = match percent_decode_str(encoded).decode_utf8() {
        Ok(decoded) => decoded,
        Err(error) => {
            tracing::warn!(%error, "gateway display name is not UTF-8 and was dropped");
            return None;
        }
    };
    let visible: String = decoded.chars().filter(|ch| !is_hidden_char(*ch)).collect();
    let text: String = visible.trim().chars().take(MAX_DISPLAY_NAME_CHARS).collect();
    (!text.is_empty()).then_some(text)
}

/// Reads the optional subject and client name headers; only v2 contexts carry them.
pub(super) fn name_headers(
    headers: &HeaderMap,
    is_v2: bool,
) -> Result<(Option<&str>, Option<&str>), McpError> {
    if !is_v2 {
        return Ok((None, None));
    }
    Ok((
        optional_name_header(headers, "x-fideslayer-context-name")?,
        optional_name_header(headers, "x-fideslayer-context-client-name")?,
    ))
}

/// Reads an optional encoded display-name header. Absent means no name; a present value must be encoded text.
fn optional_name_header<'headers>(
    headers: &'headers HeaderMap,
    name: &str,
) -> Result<Option<&'headers str>, McpError> {
    headers.get(name).map_or(Ok(None), |value| {
        value
            .to_str()
            .ok()
            .filter(|value| value.bytes().all(is_encoded_byte))
            .map(Some)
            .ok_or_else(forbidden)
    })
}

/// Bytes a percent-encoded value may contain: unreserved characters and `%`.
const fn is_encoded_byte(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'.' | b'_' | b'~' | b'%')
}
