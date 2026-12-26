use std::time::Duration;

use axum::http::{header, HeaderMap, StatusCode};

use serde::Deserialize;

use crate::modules::api::action_origin::WriteOrigin;
use super::super::{bearer_token, ApiError, AppState};
use crate::modules::api::service::flows_route_service::access_policy::SystemAction;

/// Longest wait for one Auth Service decision, so a hung call cannot hold a decision slot forever. shortcut: fixed 10 s, same as the slot wait; make it a setting when a deployment needs another bound.
const AUTHORIZE_TIMEOUT: Duration = Duration::from_secs(10);

/// A decision with the origin facts and subject of the caller that asked for it.
pub(super) struct Authorization {
    /// Whether the action is allowed.
    pub(super) allow: bool,
    /// How the caller's request arrived.
    pub(super) origin: WriteOrigin,
    /// Subject the decision was made for; `-` when Auth Service does not say.
    pub(super) subject: String,
}

/// Sends an Auth Service authorization request and returns its decision with the origin facts.
pub(super) async fn request_system_authorization(
    state: &AppState,
    headers: &HeaderMap,
    system_id: &str,
    workspace_id: &str,
    action: SystemAction,
) -> Result<Authorization, ApiError> {
    let token = bearer_token(headers)?;
    let mut trace_headers = HeaderMap::new();
    crate::telemetry::inject_current_context(&mut trace_headers);
    let response = state
        .client
        .post(format!("{}/v1/authorize", state.settings.user_management.auth_service_url))
        .header(header::AUTHORIZATION, format!("Bearer {token}"))
        .header(
            "X-Auth-Service-Key",
            &state.settings.user_management.auth_service_api_key,
        )
        .headers(trace_headers)
        .json(&super::authorization_payload::system_action(
            system_id,
            workspace_id,
            action,
        ))
        .timeout(AUTHORIZE_TIMEOUT)
        .send()
        .await?;
    if response.status() == StatusCode::UNAUTHORIZED {
        return Err(ApiError::Unauthorized);
    }
    let decision = response
        .error_for_status()?
        .json::<AuthorizationDecision>()
        .await?;
    // Absent facts and subject mean unknown and "-" until auth-service#188 ships.
    Ok(Authorization {
        allow: decision.allow,
        origin: WriteOrigin::from_bearer(
            decision.credential_type.as_deref(),
            decision.client_id.as_deref(),
        ),
        subject: bearer_subject(decision.user_id),
    })
}

/// Uses the Auth Service user id as the subject, or `-` when it is absent or empty.
fn bearer_subject(user_id: Option<String>) -> String {
    user_id
        .filter(|user_id| !user_id.is_empty())
        .unwrap_or_else(|| "-".to_string())
}

#[derive(Deserialize)]
/// Defines an Auth Service authorization decision, with optional origin facts.
struct AuthorizationDecision {
    /// Holds the allowed result.
    allow: bool,
    /// OAuth client id of the caller's token, when Auth Service sends it.
    #[serde(default)]
    client_id: Option<String>,
    /// Credential kind of the caller's token, when Auth Service sends it.
    #[serde(default)]
    credential_type: Option<String>,
    /// Internal user identifier of the caller, when Auth Service sends it.
    #[serde(default)]
    user_id: Option<String>,
}

#[cfg(test)]
#[path = "decision_tests.rs"]
mod decision_tests;
