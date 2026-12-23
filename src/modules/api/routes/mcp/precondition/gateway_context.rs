use axum::http::HeaderMap;

use super::{verify_gateway_context, ApiError, AppState, GatewayPrincipal};

/// Verifies the trusted gateway context and returns its principal.
pub(super) fn gateway_principal(
    state: &AppState,
    headers: &HeaderMap,
) -> Result<GatewayPrincipal, ApiError> {
    let secret = state
        .settings
        .mcp_gateway_context_secret
        .as_deref()
        .ok_or_else(|| {
            ApiError::Configuration(
                "MCP_GATEWAY_CONTEXT_SECRET is required for MCP flow authoring".to_string(),
            )
        })?;
    verify_gateway_context(headers, secret, crate::modules::api::clock::now_unix())
        .map_err(|_error| ApiError::Forbidden)
}
