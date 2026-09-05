use super::super::{ApiError, AppState};
use super::{encode_token, Claims};

/// Mints a signed stateless capability using the configured gateway secret.
pub(crate) fn mint_token(state: &AppState, claims: &Claims) -> Result<String, ApiError> {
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
