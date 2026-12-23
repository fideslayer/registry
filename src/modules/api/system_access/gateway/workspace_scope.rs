use axum::http::HeaderMap;

use super::super::{systems_repository::load_system, verify_gateway_context, AppState};

/// Checks whether trusted gateway context scopes a system to its workspace.
pub(super) fn gateway_context_can_view_system(
    state: &AppState,
    headers: &HeaderMap,
    system_id: &str,
) -> Option<bool> {
    let secret = state.settings.mcp_gateway_context_secret.as_deref()?;
    let principal = verify_gateway_context(headers, secret, crate::modules::api::clock::now_unix()).ok()?;
    let system = load_system(state, system_id)
        .inspect_err(|error| tracing::error!(error = %error, "system lookup failed for gateway scope"))
        .ok()??;
    Some(system.workspace_id == principal.workspace_id)
}
