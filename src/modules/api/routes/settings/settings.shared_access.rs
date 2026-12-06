use std::collections::BTreeMap;

use axum::http::HeaderMap;
use serde::Deserialize;

use super::settings_validation::{shared_entries, shared_rows};
use super::{ApiError, AppState, DeploymentEnvironment, EnvironmentSettings};
use crate::modules::api::service::user_management::authenticated_principal;

/// Notice for a save whose shared entries were not written: only owners may change them.
pub(crate) const SHARED_NOT_SAVED: &str = "Shared environments were not saved: only workspace owners can change them. Your System environments were saved.";

/// Auth Service reply to the service-only workspace roles lookup.
#[derive(Deserialize)]
struct WorkspaceRolesResponse {
    /// Active workspace roles keyed by workspace id.
    workspace_roles: BTreeMap<String, String>,
}

/// Returns whether any workspace role is `owner`.
fn has_owner(roles: &BTreeMap<String, String>) -> bool {
    roles.values().any(|role| role == "owner")
}

/// Asks Auth Service's database whether the user is an owner now; a token claim can be stale.
pub(crate) async fn auth_service_confirms_owner(
    client: &reqwest::Client,
    auth_service_url: &str,
    api_key: &str,
    auth0_sub: &str,
) -> Result<bool, ApiError> {
    let mut trace_headers = HeaderMap::new();
    crate::telemetry::inject_current_context(&mut trace_headers);
    let response = client
        .post(format!("{auth_service_url}/v1/workspace-roles"))
        .header("X-Auth-Service-Key", api_key)
        .headers(trace_headers)
        .json(&serde_json::json!({ "user_id": auth0_sub }))
        .send()
        .await?
        .error_for_status()?
        .json::<WorkspaceRolesResponse>()
        .await?;
    Ok(has_owner(&response.workspace_roles))
}

/// Returns whether the caller may write shared entries: the token claim and the database agree.
pub(crate) async fn caller_can_write_shared(
    state: &AppState,
    headers: &HeaderMap,
) -> Result<bool, ApiError> {
    let principal =
        authenticated_principal(headers, &state.client, &state.settings.user_management).await?;
    if !has_owner(&principal.workspace_roles) {
        return Ok(false);
    }
    let settings = &state.settings.user_management;
    auth_service_confirms_owner(
        &state.client,
        &settings.auth_service_url,
        &settings.auth_service_api_key,
        &principal.auth0_sub,
    )
    .await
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
#[path = "settings.shared_access_tests.rs"]
mod settings_shared_access_tests;
