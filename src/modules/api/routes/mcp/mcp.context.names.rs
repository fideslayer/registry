use percent_encoding::percent_decode_str;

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
