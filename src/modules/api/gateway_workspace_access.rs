use axum::http::HeaderMap;

use super::{verify_gateway_context, AppState};

/// Returns the workspace bound to a verified MCP gateway context, when one is present.
///
/// The gateway already validated the caller's bearer token with Auth Service and
/// signed the workspace it selected from the caller's authorized memberships, so
/// the signed workspace is the trusted workspace boundary for gateway requests.
pub(crate) fn gateway_context_workspace_id(
    state: &AppState,
    headers: &HeaderMap,
) -> Option<String> {
    let secret = state.settings.mcp_gateway_context_secret.as_deref()?;
    verify_gateway_context(headers, secret, chrono::Utc::now().timestamp())
        .ok()
        .map(|principal| principal.workspace_id)
}
