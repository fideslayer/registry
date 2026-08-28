use axum::http::HeaderMap;

use super::authorization_request::request_system_authorization;
use super::super::{systems_repository::load_system, ApiError, AppState};
use crate::modules::api::service::flows_route_service::access_policy::SystemAction;

/// Requests the Auth Service decision for a system action.
pub(super) async fn authorize_system_action(
    state: &AppState,
    headers: &HeaderMap,
    system_id: &str,
    action: SystemAction,
) -> Result<bool, ApiError> {
    let workspace_id = load_system(state, system_id)?.map(|system| system.workspace_id);
    let Some(workspace_id) = workspace_id else {
        return Ok(false);
    };
    request_system_authorization(state, headers, system_id, &workspace_id, action).await
}
