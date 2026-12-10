use axum::http::HeaderMap;
use hmac::{Hmac, KeyInit, Mac};
use sha2::Sha256;
use subtle::ConstantTimeEq;

use super::McpError;

/// Decodes and cleans the optional display names carried by v2 contexts.
#[path = "mcp.context.names.rs"]
mod names;
use names::decode_display_name;

/// Header parsing and the accepted fact values for the gateway context.
#[path = "mcp.context.headers.rs"]
mod headers;
use headers::{
    ACTOR_UNVERIFIED, CHANNELS, CREDENTIAL_TYPES, NO_CLIENT, UNKNOWN, enum_header, forbidden,
    required_header,
};

/// Defines the `CONTEXT_VERSION_V1` internal constant.
const CONTEXT_VERSION_V1: &str = "v1";
/// Defines the `CONTEXT_VERSION_V2` internal constant.
const CONTEXT_VERSION_V2: &str = "v2";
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
    /// How the request arrived: `ui`, `mcp`, `api`, or `unknown` for v1.
    pub(crate) channel: &'static str,
    /// Credential kind: `session`, `mcp_oauth`, `api_token`, or `unknown` for v1.
    pub(crate) credential_type: &'static str,
    /// OAuth client id or API token id, or `-` for a browser session.
    pub(crate) client: String,
    /// Derived actor. Always `unverified` until the passkey step-up slice.
    pub(crate) actor: &'static str,
    /// Signed-in person's display name from the v2 context, cleaned. Null when absent.
    pub(crate) subject_name: Option<String>,
    /// OAuth client display name from the v2 context, cleaned. Null when absent.
    pub(crate) client_name: Option<String>,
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
    let (name_header, client_name_header) = if version == CONTEXT_VERSION_V2 {
        (
            optional_name_header(headers, "x-fideslayer-context-name")?,
            optional_name_header(headers, "x-fideslayer-context-client-name")?,
        )
    } else {
        (None, None)
    };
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
        // Names join the signed payload only when sent, so contexts without them still verify.
        let names = if name_header.is_some() || client_name_header.is_some() {
            format!(
                "\n{}\n{}",
                name_header.unwrap_or(""),
                client_name_header.unwrap_or("")
            )
        } else {
            String::new()
        };
        format!("{base}\n{channel}\n{credential_type}\n{client}{names}")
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
        subject_name: name_header.and_then(decode_display_name),
        client_name: client_name_header.and_then(decode_display_name),
    })
}
