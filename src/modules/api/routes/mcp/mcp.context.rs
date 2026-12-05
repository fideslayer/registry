use axum::http::HeaderMap;
use hmac::{Hmac, KeyInit, Mac};
use sha2::Sha256;
use subtle::ConstantTimeEq;

use super::{mcp_error, McpError};

/// Defines the `CONTEXT_VERSION_V1` internal constant.
const CONTEXT_VERSION_V1: &str = "v1";
/// Defines the `CONTEXT_VERSION_V2` internal constant.
const CONTEXT_VERSION_V2: &str = "v2";
/// Defines the `MAX_CONTEXT_AGE_SECONDS` internal constant.
const MAX_CONTEXT_AGE_SECONDS: i64 = 60;
/// Defines the `CHANNELS` internal constant.
const CHANNELS: [&str; 3] = ["ui", "mcp", "api"];
/// Defines the `CREDENTIAL_TYPES` internal constant.
const CREDENTIAL_TYPES: [&str; 3] = ["session", "mcp_oauth", "api_token"];
/// Fact value for a v1 context, which does not carry it.
const UNKNOWN: &str = "unknown";
/// Client value for a browser session, and for every v1 context.
const NO_CLIENT: &str = "-";
/// Actor value for every request until the passkey step-up slice.
const ACTOR_UNVERIFIED: &str = "unverified";
/// Defines the `HmacSha256` internal type.
type HmacSha256 = Hmac<Sha256>;

#[derive(Debug, Clone, Eq, PartialEq)]
/// Gateway identity trusted only after HMAC context verification.
pub(crate) struct GatewayPrincipal {
    /// Stable user identifier from the gateway.
    pub(crate) user_id: String,
    /// Workspace boundary from the gateway.
    pub(crate) workspace_id: String,
    /// How the request arrived: `ui`, `mcp`, `api`, or `unknown` for v1.
    pub(crate) channel: &'static str,
    /// Credential kind: `session`, `mcp_oauth`, `api_token`, or `unknown` for v1.
    pub(crate) credential_type: &'static str,
    /// OAuth client id or API token id, or `-` for a browser session.
    pub(crate) client: String,
    /// Derived actor. Always `unverified` until the passkey step-up slice.
    pub(crate) actor: &'static str,
}

/// Verifies a signed v1 or v2 gateway context with a bounded issue timestamp.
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
    if now < issued_at || now - issued_at > MAX_CONTEXT_AGE_SECONDS {
        return Err(forbidden());
    }
    let (channel, credential_type, client) = if version == CONTEXT_VERSION_V2 {
        (
            enum_header(headers, "x-fideslayer-context-channel", &CHANNELS)?,
            enum_header(
                headers,
                "x-fideslayer-context-credential-type",
                &CREDENTIAL_TYPES,
            )?,
            required_header(headers, "x-fideslayer-context-client")?,
        )
    } else if version == CONTEXT_VERSION_V1 {
        (UNKNOWN, UNKNOWN, NO_CLIENT)
    } else {
        return Err(forbidden());
    };
    let base = format!("{version}\n{user_id}\n{workspace_id}\n{issued_at}\n{nonce}");
    let payload = if version == CONTEXT_VERSION_V2 {
        format!("{base}\n{channel}\n{credential_type}\n{client}")
    } else {
        base
    };
    let mut mac = HmacSha256::new_from_slice(secret.as_bytes()).map_err(|_error| forbidden())?;
    mac.update(payload.as_bytes());
    let expected = hex::encode(mac.finalize().into_bytes());
    if signature.as_bytes().ct_eq(expected.as_bytes()).unwrap_u8() != 1 {
        return Err(forbidden());
    }
    Ok(GatewayPrincipal {
        user_id: user_id.to_string(),
        workspace_id: workspace_id.to_string(),
        channel,
        credential_type,
        client: client.to_string(),
        actor: ACTOR_UNVERIFIED,
    })
}

/// Reads a v2 fact that must be one of the allowed values.
fn enum_header(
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
