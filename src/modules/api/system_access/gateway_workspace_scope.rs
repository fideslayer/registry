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
    let workspace_id = load_system(state, system_id).ok()??.workspace_id;
    Some(workspace_id == principal.workspace_id)
}
