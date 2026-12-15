//! Workspace switch for "not applicable" PR validation. Only a workspace owner may change it.
use axum::extract::Path;
use axum::http::HeaderMap;
use serde::{Deserialize, Serialize};

use super::{ApiError, AppState, Arc, Json, State};

#[derive(Debug, Serialize, Deserialize, utoipa::ToSchema)]
/// Workspace setting for "not applicable" PR validation. Off by default.
pub(crate) struct NotApplicableSetting {
    /// On: a System member with edit access may record "not applicable" for a pull request.
    pub(crate) allow_not_applicable_validation: bool,
}

/// Reads the workspace's "not applicable" switch. Any workspace member may read it.
#[utoipa::path(
    get,
    path = "/api/v1/workspaces/{workspace_id}/settings/not-applicable",
    params(("workspace_id" = String, Path, description = "Workspace identifier")),
    responses(
        (status = 200, description = "Switch state", body = NotApplicableSetting),
        (status = 401, description = "Bearer token rejected"),
        (status = 403, description = "Not a member of the workspace")
    )
)]
pub(crate) async fn get_not_applicable_setting(
    State(state): State<Arc<AppState>>,
    Path(workspace_id): Path<String>,
    headers: HeaderMap,
) -> Result<Json<NotApplicableSetting>, ApiError> {
    let allow_not_applicable_validation = read_switch(&state, &headers, &workspace_id).await?;
    Ok(Json(NotApplicableSetting {
        allow_not_applicable_validation,
    }))
}

/// Turns the "not applicable" switch on or off. Only a workspace owner may change it.
#[utoipa::path(
    put,
    path = "/api/v1/workspaces/{workspace_id}/settings/not-applicable",
    params(("workspace_id" = String, Path, description = "Workspace identifier")),
    request_body = NotApplicableSetting,
    responses(
        (status = 200, description = "Saved switch state", body = NotApplicableSetting),
        (status = 401, description = "Bearer token rejected"),
        (status = 403, description = "Caller is not an owner of this workspace")
    )
)]
pub(crate) async fn put_not_applicable_setting(
    State(state): State<Arc<AppState>>,
    Path(workspace_id): Path<String>,
    headers: HeaderMap,
    Json(setting): Json<NotApplicableSetting>,
) -> Result<Json<NotApplicableSetting>, ApiError> {
    let allow = write_switch(&state, &headers, &workspace_id, setting.allow_not_applicable_validation).await?;
    Ok(Json(NotApplicableSetting {
        allow_not_applicable_validation: allow,
    }))
}

#[path = "switch/switch.service.rs"]
/// Reads and saves the workspace "not applicable" switch with the REST rules.
mod switch_service;
pub(crate) use switch_service::{read_switch, write_switch};

#[cfg(test)]
#[path = "settings.validation_toggle_tests.rs"]
mod tests;
