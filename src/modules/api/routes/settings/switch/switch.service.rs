use axum::http::{header, HeaderMap};

use crate::modules::api::service::{
    settings_route::validation_store::{load_switch, save_switch},
    settings_service::settings_shared_access::{auth_service_confirms_owner, is_workspace_owner},
    system_access::{require_workspace_membership, verified_gateway_principal},
    user_management::authenticated_principal,
    ApiError, AppState,
};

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

