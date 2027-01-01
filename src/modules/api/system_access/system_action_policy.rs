use axum::http::HeaderMap;

use super::{
    authorization_client::authorize_system_action,
    gateway_workspace_scope::gateway_context_can_view_system,
    system_identifiers::normalized_system_id,
};
use super::super::{verify_gateway_context, ApiError, AppState};
use crate::modules::api::action_origin::WriteOrigin;
use crate::modules::api::service::flows_route_service::access_policy::SystemAction;
use crate::modules::api::service::user_management::authenticated_principal;

/// Requires permission to perform an action on the supplied system.
pub(crate) async fn require_system_action(
    state: &AppState,
    headers: &HeaderMap,
    system_id: &str,
    action: SystemAction,
) -> Result<(), ApiError> {
    require_system_action_origin(state, headers, system_id, action)
        .await
        .map(|_| ())
}

/// Requires permission for a write and returns the caller's origin and subject.
pub(crate) async fn require_system_action_origin(
    state: &AppState,
    headers: &HeaderMap,
    system_id: &str,
    action: SystemAction,
) -> Result<(WriteOrigin, String), ApiError> {
    let system_id = normalized_system_id(system_id)?;
    let decision = authorize_system_action(state, headers, &system_id, action).await?;
    if decision.allow {
        Ok((decision.origin, decision.subject))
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
    Ok(authorize_system_action(state, headers, &system_id, SystemAction::ViewSystem)
        .await?
        .allow)
}

/// Rejects an unauthenticated caller of a list operation, even when there is nothing to list.
///
/// Signed gateway context authenticates by itself; any other request needs a bearer token
/// that the scoped-token check or Auth Service accepts.
pub(crate) async fn require_list_caller(
    state: &AppState,
    headers: &HeaderMap,
) -> Result<(), ApiError> {
    let gateway_secret = state.settings.mcp_gateway_context_secret.as_deref();
    if let Some(secret) = gateway_secret {
        match verify_gateway_context(headers, secret, crate::modules::api::clock::now_unix()) {
            Ok(_) => return Ok(()),
            // Browser requests carry no gateway headers; only a presented context is logged.
            Err(_) if headers.contains_key("x-fideslayer-context-signature") => {
                tracing::warn!("gateway context presented but failed verification");
            }
            Err(_) => {}
        }
    }
    // A scoped token is verified locally; the Workspace is irrelevant here, items are filtered later.
    if super::super::verified_workspace_token(headers, &state.client, "")
        .await?
        .is_some()
    {
        return Ok(());
    }
    authenticated_principal(headers, &state.client, &state.settings.user_management)
        .await
        .map(|_principal| ())
}
