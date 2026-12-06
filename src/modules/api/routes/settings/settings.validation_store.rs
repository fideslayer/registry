//! Stored "not applicable" switch and the Auth Service owner check that guards writes to it.
use std::collections::BTreeMap;

use axum::http::HeaderMap;
use serde::Deserialize;

use super::{ApiError, AppState};

#[derive(Deserialize)]
/// Auth Service reply to the workspace roles lookup.
struct WorkspaceRolesReply {
    /// Roles keyed by workspace id.
    workspace_roles: BTreeMap<String, String>,
}

/// Returns whether the roles make the user `owner` of this workspace, and no other.
pub(crate) fn is_workspace_owner(roles: &BTreeMap<String, String>, workspace_id: &str) -> bool {
    roles.get(workspace_id).is_some_and(|role| role == "owner")
}

/// Asks Auth Service's database whether the user is an owner now; a token claim can be stale.
pub(crate) async fn auth_service_confirms_owner(
    state: &AppState,
    auth0_sub: &str,
    workspace_id: &str,
) -> Result<bool, ApiError> {
    let auth = &state.settings.user_management;
    let mut trace_headers = HeaderMap::new();
    crate::telemetry::inject_current_context(&mut trace_headers);
    let response = state
        .client
        .post(format!("{}/v1/workspace-roles", auth.auth_service_url))
        .header("X-Auth-Service-Key", &auth.auth_service_api_key)
        .headers(trace_headers)
        .json(&serde_json::json!({ "user_id": auth0_sub }))
        .send()
        .await?;
    // Logs the status only: the request carries the service key and the user id.
    if let Err(error) = response.error_for_status_ref() {
        tracing::warn!(status = ?error.status(), "workspace-role check refused by Auth Service");
        return Err(error.into());
    }
    let reply = response.json::<WorkspaceRolesReply>().await?;
    Ok(is_workspace_owner(&reply.workspace_roles, workspace_id))
}

/// Reads the switch. A missing row means off.
pub(crate) fn load_switch(db: &mut postgres::Client, workspace_id: &str) -> Result<bool, ApiError> {
    let row = db.query_opt(
        "SELECT allow_not_applicable_validation FROM workspace_validation_settings WHERE workspace_id = $1",
        &[&workspace_id],
    )?;
    Ok(row.is_some_and(|row| row.get(0)))
}

/// Writes the switch and who changed it.
pub(crate) fn save_switch(
    db: &mut postgres::Client,
    workspace_id: &str,
    allow: bool,
    actor: &str,
) -> Result<(), ApiError> {
    let now = crate::modules::api::clock::now_rfc3339();
    db.execute(
        "INSERT INTO workspace_validation_settings (workspace_id, allow_not_applicable_validation, updated_by, updated_at) \
         VALUES ($1, $2, $3, $4) \
         ON CONFLICT (workspace_id) DO UPDATE SET allow_not_applicable_validation = EXCLUDED.allow_not_applicable_validation, \
         updated_by = EXCLUDED.updated_by, updated_at = EXCLUDED.updated_at",
        &[&workspace_id, &allow, &actor, &now],
    )?;
    Ok(())
}
