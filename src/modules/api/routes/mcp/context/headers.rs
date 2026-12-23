use axum::http::HeaderMap;

use super::super::{mcp_error, McpError};

/// Fact value for a v1 context, which does not carry it.
pub(super) const UNKNOWN: &str = "unknown";
/// Client value for a browser session, and for every v1 context.
pub(super) const NO_CLIENT: &str = "-";
/// Actor value for every request until the passkey step-up slice.
pub(super) const ACTOR_UNVERIFIED: &str = "unverified";

/// Defines the `CHANNELS` internal constant.
pub(super) const CHANNELS: [&str; 3] = ["ui", "mcp", "api"];
/// Defines the `CREDENTIAL_TYPES` internal constant.
pub(super) const CREDENTIAL_TYPES: [&str; 3] = ["session", "mcp_oauth", "api_token"];

/// Reads the channel, credential type and client facts for a context version; v1 carries none.
pub(super) fn facts<'headers>(
    headers: &'headers HeaderMap,
    version: &str,
) -> Result<(&'static str, &'static str, &'headers str), McpError> {
    match version {
        super::CONTEXT_VERSION_V2 => Ok((
            enum_header(headers, "x-fideslayer-context-channel", &CHANNELS)?,
            enum_header(
                headers,
                "x-fideslayer-context-credential-type",
                &CREDENTIAL_TYPES,
            )?,
            required_header(headers, "x-fideslayer-context-client")?,
        )),
        super::CONTEXT_VERSION_V1 => Ok((UNKNOWN, UNKNOWN, NO_CLIENT)),
        _ => Err(forbidden()),
    }
}

/// Reads a v2 fact that must be one of the allowed values.
pub(super) fn enum_header(
    headers: &HeaderMap,
    name: &str,
    allowed: &[&'static str],
) -> Result<&'static str, McpError> {
    let value = required_header(headers, name)?;
    allowed
        .iter()
        .copied()
        .find(|allowed_value| *allowed_value == value)
        .ok_or_else(forbidden)
}

/// Reads a nonempty identifier-like gateway header without unsafe characters.
pub(super) fn required_header<'headers>(
    headers: &'headers HeaderMap,
    name: &str,
) -> Result<&'headers str, McpError> {
    let value = headers
        .get(name)
        .and_then(|value| value.to_str().ok())
        .filter(|value| is_safe_value(value))
        .ok_or_else(forbidden)?;
    Ok(value)
}

/// Accepts stable identifier values only, excluding whitespace and delimiters.
fn is_safe_value(value: &str) -> bool {
    !value.is_empty()
        && value.bytes().all(|byte| {
            byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.' | b':' | b'@' | b'|')
        })
}

/// Returns the generic error used for all gateway context failures.
pub(super) fn forbidden() -> McpError {
    mcp_error(-32000, "MCP authorization failed")
}
