/// Version marker for stateless MCP capability tokens.
const TOKEN_VERSION: &str = "mcp-precondition-v1";
/// Lifetime of a stateless MCP capability token.
const TOKEN_TTL_SECONDS: i64 = 60;
/// HMAC implementation used to sign capability tokens.
type HmacSha256 = Hmac<Sha256>;

#[derive(Debug, Clone, Serialize, Deserialize)]
/// Claims carried by a signed stateless precondition capability.
struct Claims {
    /// Capability format version.
    version: String,
    /// Unix timestamp at which the capability was issued.
    issued_at: i64,
    /// Unix timestamp at which the capability expires.
    expires_at: i64,
    /// Authenticated principal bound to the capability.
    principal: String,
    /// Workspace bound to the capability.
    workspace: String,
    /// Catalog kind bound to the capability.
    catalog: String,
    /// Operation that produced the capability.
    source: String,
    /// Operation authorized to consume the capability.
    target: String,
    /// SHA-256 hash of the Flow IDs and names returned by discovery.
    flows: String,
}

/// Mints a signed stateless capability using the configured gateway secret.
fn mint_token(state: &AppState, claims: &Claims) -> Result<String, ApiError> {
    let secret = state
        .settings
        .mcp_gateway_context_secret
        .as_deref()
        .ok_or_else(|| {
            ApiError::Configuration(
                "MCP_GATEWAY_CONTEXT_SECRET is required for MCP flow authoring".to_string(),
            )
        })?;
    encode_token(secret, claims)
        .map_err(|_error| ApiError::Configuration("failed to encode MCP capability".to_string()))
}

/// Encodes and signs capability claims without persisting them.
fn encode_token(secret: &str, claims: &Claims) -> Result<String, serde_json::Error> {
    let body = serde_json::to_vec(&claims)?;
    let mut mac = HmacSha256::new_from_slice(secret.as_bytes())
        .map_err(|_error| serde_json::Error::io(std::io::Error::other("invalid secret")))?;
    mac.update(&body);
    Ok(format!(
        "{}.{}",
        hex::encode(body),
        hex::encode(mac.finalize().into_bytes())
    ))
}

/// Verifies a capability against the configured gateway secret.
fn verify_token(state: &AppState, token: &str, now: i64) -> Result<Claims, McpError> {
    let secret = state
        .settings
        .mcp_gateway_context_secret
        .as_deref()
        .ok_or_else(|| mcp_error(-32000, "MCP authorization failed"))?;
    verify_encoded_token(secret, token, now)
}

/// Verifies the encoded token signature and time claims.
fn verify_encoded_token(secret: &str, token: &str, now: i64) -> Result<Claims, McpError> {
    let (body_hex, sig_hex) = token
        .split_once('.')
        .ok_or_else(|| mcp_error(-32000, "MCP authorization failed"))?;
    let body =
        hex::decode(body_hex).map_err(|_error| mcp_error(-32000, "MCP authorization failed"))?;
    let signature =
        hex::decode(sig_hex).map_err(|_error| mcp_error(-32000, "MCP authorization failed"))?;
    let mut mac = HmacSha256::new_from_slice(secret.as_bytes())
        .map_err(|_error| mcp_error(-32000, "MCP authorization failed"))?;
    mac.update(&body);
    if mac.verify_slice(&signature).is_err() {
        return Err(mcp_error(-32000, "MCP authorization failed"));
    }
    let claims: Claims = serde_json::from_slice(&body)
        .map_err(|_error| mcp_error(-32000, "MCP authorization failed"))?;
    if claims.version != TOKEN_VERSION || now < claims.issued_at || now >= claims.expires_at {
        return Err(mcp_error(-32000, "MCP authorization failed"));
    }
    Ok(claims)
}
