use axum::http::HeaderMap;

use super::authorization_payload::action_name;
use super::authorization_request::request_system_authorization;
use super::gateway_service_authorization::{
    gateway_authorized_workspace_action, verified_gateway_principal,
};
use super::super::{systems_repository::load_system, ApiError, AppState};
use crate::modules::api::service::flows_route_service::access_policy::SystemAction;

/// Requests the Auth Service decision for a system action.
///
/// Browser callers forward their bearer token, unchanged. The Gateway never holds or
/// forwards a bearer for downstream REST calls, so when none is present this instead
/// verifies the Gateway's signed identity assertion and confirms the same action against
/// Auth Service's persisted membership, keeping Auth Service authoritative either way.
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
    if !headers.contains_key(axum::http::header::AUTHORIZATION) {
        let principal = verified_gateway_principal(state, headers)?;
        if principal.workspace_id != workspace_id {
            return Ok(false);
        }
        return gateway_authorized_workspace_action(
            state,
            &principal.user_id,
            &workspace_id,
            action_name(action),
        )
        .await;
    }
    request_system_authorization(state, headers, system_id, &workspace_id, action).await
}
