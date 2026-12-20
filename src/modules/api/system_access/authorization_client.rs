use axum::http::HeaderMap;

use super::authorization_payload::action_name;
use super::authorization_request::{request_system_authorization, Authorization};
use super::gateway_service_authorization::{
    gateway_authorized_workspace_action, verified_gateway_principal,
};
use super::super::{systems_repository::load_system, ApiError, AppState};
use crate::modules::api::action_origin::WriteOrigin;
use crate::modules::api::service::flows_route_service::access_policy::SystemAction;

/// Requests the Auth Service decision for a system action, with the caller's origin facts.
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
) -> Result<Authorization, ApiError> {
    let workspace_id = load_system(state, system_id)?.map(|system| system.workspace_id);
    let Some(workspace_id) = workspace_id else {
        return Ok(denied());
    };
    match super::super::verified_workspace_token(headers, &state.client, &workspace_id).await? {
        Some(super::super::TokenWorkspace::InWorkspace(subject)) => {
            let allow = gateway_authorized_workspace_action(
                state,
                &subject,
                &workspace_id,
                action_name(action),
            )
            .await?;
            return Ok(Authorization {
                allow,
                origin: WriteOrigin::scoped_token(),
                subject,
            });
        }
        Some(super::super::TokenWorkspace::OtherWorkspace) => {
            tracing::debug!("scoped registry token is for another workspace; the item is hidden");
            return Ok(denied());
        }
        None => {}
    }
    if !headers.contains_key(axum::http::header::AUTHORIZATION) {
        let principal = verified_gateway_principal(state, headers)?;
        if principal.workspace_id != workspace_id {
            return Ok(denied());
        }
        let allow = gateway_authorized_workspace_action(
            state,
            &principal.user_id,
            &workspace_id,
            action_name(action),
        )
        .await?;
        return Ok(Authorization {
            allow,
            origin: WriteOrigin::from_gateway(&principal),
            subject: principal.user_id,
        });
    }
    request_system_authorization(state, headers, system_id, &workspace_id, action).await
}

/// A denied decision for callers whose system or workspace does not match.
fn denied() -> Authorization {
    Authorization {
        allow: false,
        origin: WriteOrigin::unknown(),
        subject: "-".to_string(),
    }
}
