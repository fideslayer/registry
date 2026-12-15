use axum::http::HeaderMap;
use percent_encoding::percent_decode_str;

use super::super::McpError;
use super::headers::forbidden;

/// Longest display name kept, in characters.
const MAX_DISPLAY_NAME_CHARS: usize = 100;

/// Decodes a percent-encoded name from the signed context and cleans it as display text.
/// Control characters are dropped before the length cap; empty results are null.
pub(super) fn decode_display_name(encoded: &str) -> Option<String> {
    let decoded = percent_decode_str(encoded).decode_utf8().ok()?;
    let text: String = decoded
        .chars()
        .filter(|ch| !ch.is_control())
        .take(MAX_DISPLAY_NAME_CHARS)
        .collect();
    let text = text.trim();
    (!text.is_empty()).then(|| text.to_string())
}

/// Reads the optional subject and client name headers; only v2 contexts carry them.
pub(super) fn name_headers<'headers>(
    headers: &'headers HeaderMap,
    is_v2: bool,
) -> Result<(Option<&'headers str>, Option<&'headers str>), McpError> {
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
