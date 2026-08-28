use axum::http::HeaderMap;

use super::{
    authorization_client::authorize_system_action,
    gateway_workspace_scope::gateway_context_can_view_system,
    system_identifiers::normalized_system_id,
};
use super::super::{ApiError, AppState};
use crate::modules::api::service::flows_route_service::access_policy::SystemAction;

/// Requires permission to perform an action on the supplied system.
pub(crate) async fn require_system_action(
    state: &AppState,
    headers: &HeaderMap,
    system_id: &str,
    action: SystemAction,
) -> Result<(), ApiError> {
    let system_id = normalized_system_id(system_id)?;
    if authorize_system_action(state, headers, &system_id, action).await? {
        Ok(())
    } else {
        Err(ApiError::Forbidden)
    }
}

/// Returns whether the caller can view the supplied system.
pub(crate) async fn can_view_system(
    state: &AppState,
    headers: &HeaderMap,
    system_id: &str,
) -> Result<bool, ApiError> {
    let system_id = normalized_system_id(system_id)?;
    if let Some(allowed) = gateway_context_can_view_system(state, headers, &system_id) {
        return Ok(allowed);
    }
    authorize_system_action(state, headers, &system_id, SystemAction::ViewSystem).await
}
