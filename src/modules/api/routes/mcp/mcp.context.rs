use axum::http::HeaderMap;
use hmac::{Hmac, KeyInit, Mac};
use sha2::Sha256;
use subtle::ConstantTimeEq;

use super::{mcp_error, McpError};

/// Defines the `CONTEXT_VERSION` internal constant.
const CONTEXT_VERSION: &str = "v1";
/// Defines the `MAX_CONTEXT_AGE_SECONDS` internal constant.
const MAX_CONTEXT_AGE_SECONDS: i64 = 60;
/// Defines the `HmacSha256` internal type.
type HmacSha256 = Hmac<Sha256>;

#[derive(Debug, Clone, Eq, PartialEq)]
/// Gateway identity trusted only after HMAC context verification.
pub(crate) struct GatewayPrincipal {
    /// Stable user identifier from the gateway.
    pub(crate) user_id: String,
    /// Workspace boundary from the gateway.
    pub(crate) workspace_id: String,
}

/// Verifies a signed v1 gateway context with a bounded issue timestamp.
pub(crate) fn verify_gateway_context(
    headers: &HeaderMap,
    secret: &str,
    now: i64,
) -> Result<GatewayPrincipal, McpError> {
    let version = required_header(headers, "x-fideslayer-context-version")?;
    let user_id = required_header(headers, "x-fideslayer-context-sub")?;
    let workspace_id = required_header(headers, "x-fideslayer-context-workspace-id")?;
    let issued_at = required_header(headers, "x-fideslayer-context-issued-at")?;
    let nonce = required_header(headers, "x-fideslayer-context-nonce")?;
    let signature = required_header(headers, "x-fideslayer-context-signature")?;
    let issued_at = issued_at.parse::<i64>().map_err(|_error| forbidden())?;
    if version != CONTEXT_VERSION || now < issued_at || now - issued_at > MAX_CONTEXT_AGE_SECONDS {
        return Err(forbidden());
    }
    let payload = format!("{version}\n{user_id}\n{workspace_id}\n{issued_at}\n{nonce}");
    let mut mac = HmacSha256::new_from_slice(secret.as_bytes()).map_err(|_error| forbidden())?;
    mac.update(payload.as_bytes());
    let expected = hex::encode(mac.finalize().into_bytes());
    if signature.as_bytes().ct_eq(expected.as_bytes()).unwrap_u8() != 1 {
        return Err(forbidden());
    }
    Ok(GatewayPrincipal {
        user_id: user_id.to_string(),
        workspace_id: workspace_id.to_string(),
    })
}

/// Reads a nonempty identifier-like gateway header without unsafe characters.
fn required_header<'headers>(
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
fn forbidden() -> McpError {
    mcp_error(-32000, "MCP authorization failed")
}
