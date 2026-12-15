//! Workspace switch for "not applicable" PR validation. Only a workspace owner may change it.
use axum::extract::Path;
use axum::http::{header, HeaderMap};
use serde::{Deserialize, Serialize};
use super::validation_store::{load_switch, save_switch};
use super::{ApiError, AppState, Arc, Json, State};
use crate::modules::api::service::settings_service::settings_shared_access::{
    auth_service_confirms_owner, is_workspace_owner,
};
use crate::modules::api::service::system_access::{
    require_workspace_membership, verified_gateway_principal,
};
use crate::modules::api::service::user_management::authenticated_principal;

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

/// Reads the workspace switch for a caller who belongs to the workspace.
pub(crate) async fn read_switch(
    state: &AppState,
    headers: &HeaderMap,
    workspace_id: &str,
) -> Result<bool, ApiError> {
    require_workspace_membership(state, headers, workspace_id).await?;
    state.with_db(|db| load_switch(db, workspace_id))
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

/// Saves the workspace switch for a workspace owner, after Auth Service confirms the owner.
pub(crate) async fn write_switch(
    state: &AppState,
    headers: &HeaderMap,
    workspace_id: &str,
    allow: bool,
) -> Result<bool, ApiError> {
    let auth = &state.settings.user_management;
    // (actor, Auth0 sub). The Gateway sends no bearer, so its signed sub is the Auth0 sub.
    let (actor, auth0_sub) = if headers.contains_key(header::AUTHORIZATION) {
        let principal = authenticated_principal(headers, &state.client, auth).await?;
        // The token claim decides first; Auth Service must confirm it too.
        if !is_workspace_owner(&principal.workspace_roles, workspace_id) {
            return Err(ApiError::Forbidden);
        }
        (principal.user_id, principal.auth0_sub)
    } else {
        let principal = verified_gateway_principal(state, headers)?;
        if principal.workspace_id != workspace_id {
            return Err(ApiError::Forbidden);
        }
        (principal.user_id.clone(), principal.user_id)
    };
    let (url, key) = (&auth.auth_service_url, &auth.auth_service_api_key);
    if !auth_service_confirms_owner(&state.client, url, key, &auth0_sub, workspace_id).await? {
        return Err(ApiError::Forbidden);
    }
    state.with_db(|db| save_switch(db, workspace_id, allow, &actor))?;
    Ok(allow)
}

#[cfg(test)]
#[path = "settings.validation_toggle_tests.rs"]
mod tests;
