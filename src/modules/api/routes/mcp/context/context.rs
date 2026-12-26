use super::McpError;
use crate::modules::api::action_origin_client_label::THIRD_PARTY_MCP_CLIENT_LABEL;
use axum::http::HeaderMap;
use hmac::{Hmac, KeyInit, Mac};
use sha2::Sha256;
use subtle::ConstantTimeEq;

/// Decodes and cleans the optional display names carried by v2 contexts.
#[path = "names.rs"]
mod names;
use names::{decode_display_name, name_headers};

/// Gateway identity trusted only after HMAC context verification.
#[path = "principal.rs"]
mod principal;
pub(crate) use principal::GatewayPrincipal;

/// Header parsing and the accepted fact values for the gateway context.
#[path = "headers.rs"]
mod headers;
use headers::{facts, forbidden, required_header, ACTOR_UNVERIFIED};

/// Defines the `CONTEXT_VERSION_V1` internal constant.
const CONTEXT_VERSION_V1: &str = "v1";
/// Defines the `CONTEXT_VERSION_V2` internal constant.
const CONTEXT_VERSION_V2: &str = "v2";
/// Defines the `MAX_CONTEXT_AGE_SECONDS` internal constant.
const MAX_CONTEXT_AGE_SECONDS: i64 = 60;
/// Defines the `HmacSha256` internal type.
type HmacSha256 = Hmac<Sha256>;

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
    let (name_header, client_name_header) = name_headers(headers, version == CONTEXT_VERSION_V2)?;
    let (channel, credential_type, client) = facts(headers, version)?;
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
    // Only a third-party MCP client (an OAuth client on the mcp channel) picks its own name when it
    // registers, so only it gets the fixed label, whenever a client name came with the context.
    let third_party_client = channel == "mcp" && credential_type == "mcp_oauth";
    let client_named = client_name_header.is_some_and(|name| !name.is_empty());
    Ok(GatewayPrincipal {
        user_id: user_id.to_string(),
        workspace_id: workspace_id.to_string(),
        channel,
        credential_type,
        client: client.to_string(),
        actor: ACTOR_UNVERIFIED,
        subject_name: name_header.and_then(decode_display_name),
        client_name: (third_party_client && client_named)
            .then(|| THIRD_PARTY_MCP_CLIENT_LABEL.to_string()),
    })
}
