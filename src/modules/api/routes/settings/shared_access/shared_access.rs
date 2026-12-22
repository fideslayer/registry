use std::collections::BTreeMap;

use axum::http::HeaderMap;
use serde::Deserialize;

use super::settings_validation::{shared_entries, shared_rows, SHARED_NOT_SAVED};
use super::{ApiError, AppState, DeploymentEnvironment, EnvironmentSettings};
use crate::modules::api::service::user_management::authenticated_principal;

/// Auth Service reply to the workspace roles lookup.
#[derive(Deserialize)]
struct WorkspaceRolesResponse {
    /// Roles keyed by workspace id.
    workspace_roles: BTreeMap<String, String>,
}

/// Returns whether the roles make the user `owner` of this workspace, and no other.
pub(crate) fn is_workspace_owner(roles: &BTreeMap<String, String>, workspace_id: &str) -> bool {
    roles.get(workspace_id).is_some_and(|role| role == "owner")
}

/// Asks Auth Service's database whether the user is an owner now; a token claim can be stale.
pub(crate) async fn auth_service_confirms_owner(
    client: &reqwest::Client,
    auth_service_url: &str,
    api_key: &str,
    auth0_sub: &str,
    workspace_id: &str,
) -> Result<bool, ApiError> {
    let mut trace_headers = HeaderMap::new();
    crate::telemetry::inject_current_context(&mut trace_headers);
    let response = client
        .post(format!("{auth_service_url}/v1/workspace-roles"))
        .header("X-Auth-Service-Key", api_key)
        .headers(trace_headers)
        .json(&serde_json::json!({ "user_id": auth0_sub }))
        .send()
        .await?;
    if let Err(error) = response.error_for_status_ref() {
        // Logs the status only: the request carries the service key and the user id.
        tracing::warn!(status = ?error.status(), "workspace-role check refused by Auth Service");
        return Err(error.into());
    }
    let response = response.json::<WorkspaceRolesResponse>().await?;
    Ok(is_workspace_owner(&response.workspace_roles, workspace_id))
}

/// Returns whether the request asks to change the shared list: it has entries that differ.
pub(crate) fn shared_change_requested(requested: &EnvironmentSettings, stored: &EnvironmentSettings) -> bool {
    !shared_rows(requested).is_empty() && shared_entries(requested) != shared_entries(stored)
}

/// Returns whether the caller may write this workspace's shared entries: the token claim and the
/// database agree. A caller without a bearer token (such as the Gateway) cannot write them.
pub(crate) async fn caller_can_write_shared(
    state: &AppState,
    headers: &HeaderMap,
    workspace_id: &str,
) -> Result<bool, ApiError> {
    let user_management = &state.settings.user_management;
    let principal = match authenticated_principal(headers, &state.client, user_management).await {
        Ok(principal) => principal,
        Err(ApiError::Unauthorized | ApiError::CredentialMissing | ApiError::CredentialScheme | ApiError::SignInUnavailable) => return Ok(false),
        Err(error) => return Err(error),
    };
    if !is_workspace_owner(&principal.workspace_roles, workspace_id) {
        return Ok(false);
    }
    let auth = user_management;
    auth_service_confirms_owner(&state.client, &auth.auth_service_url, &auth.auth_service_api_key, &principal.auth0_sub, workspace_id).await
}

/// Picks the shared rows to store and the notices for a save.
pub(crate) fn pick_shared_rows(
    requested: &EnvironmentSettings,
    stored: &EnvironmentSettings,
    may_write: bool,
) -> (Vec<DeploymentEnvironment>, Vec<String>) {
    let requested_rows = shared_rows(requested);
    if requested_rows.is_empty() || shared_entries(requested) == shared_entries(stored) {
        (shared_rows(stored), Vec::new())
    } else if may_write {
        (requested_rows, Vec::new())
    } else {
        (shared_rows(stored), vec![SHARED_NOT_SAVED.to_string()])
    }
}

#[cfg(test)]
#[path = "tests.rs"]
mod settings_shared_access_tests;
