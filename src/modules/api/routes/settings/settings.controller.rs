use axum::{extract::Query as QueryParams, http::HeaderMap};
use serde::Deserialize;

use super::settings_types::EnvironmentSettingsSaved;
use super::{ApiError, AppState, Arc, EnvironmentSettings, Json, State};
use crate::modules::api::service::settings_service::{
    replace_environment_settings, visible_environment_settings,
};
use crate::modules::api::service::user_management::authenticated_principal;

/// The workspace whose shared default environments a request reads or writes.
#[derive(Deserialize)]
pub(crate) struct WorkspaceQuery {
    /// Workspace identifier. Older clients omit it: the caller's only workspace is then used.
    workspace_id: Option<String>,
}

/// Returns the query's workspace, or the caller's only workspace when the query omits it.
async fn requested_workspace(
    state: &AppState,
    headers: &HeaderMap,
    query: WorkspaceQuery,
) -> Result<String, ApiError> {
    if let Some(workspace_id) = query.workspace_id {
        return Ok(workspace_id);
    }
    let principal =
        authenticated_principal(headers, &state.client, &state.settings.user_management).await?;
    let mut workspaces = principal.workspace_roles.keys();
    match (workspaces.next(), workspaces.next()) {
        (Some(only), None) => Ok(only.clone()),
        _ => Err(ApiError::BadRequest(
            "workspace_id is required when the caller belongs to more than one workspace"
                .to_string(),
        )),
    }
}

/// Loads a workspace's predefined environment settings: its System environments and shared defaults.
#[utoipa::path(
    get,
    path = "/api/v1/settings/environments",
    params(("workspace_id" = Option<String>, Query, description = "Workspace identifier; defaults to the caller's only workspace")),
    responses((status = 200, description = "Environment settings", body = EnvironmentSettings))
)]
pub(crate) async fn get_environment_settings(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    QueryParams(query): QueryParams<WorkspaceQuery>,
) -> Result<Json<EnvironmentSettings>, ApiError> {
    let workspace_id = requested_workspace(&state, &headers, query).await?;
    Ok(Json(
        visible_environment_settings(&state, &headers, &workspace_id).await?,
    ))
}

/// Replaces a workspace's predefined environment settings. Only its owners change shared defaults.
#[utoipa::path(
    put,
    path = "/api/v1/settings/environments",
    params(("workspace_id" = Option<String>, Query, description = "Workspace identifier; defaults to the caller's only workspace")),
    request_body = EnvironmentSettings,
    responses((status = 200, description = "Updated environment settings", body = EnvironmentSettingsSaved))
)]
pub(crate) async fn update_environment_settings(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    QueryParams(query): QueryParams<WorkspaceQuery>,
    Json(settings): Json<EnvironmentSettings>,
) -> Result<Json<EnvironmentSettingsSaved>, ApiError> {
    let workspace_id = requested_workspace(&state, &headers, query).await?;
    Ok(Json(
        replace_environment_settings(&state, &headers, &workspace_id, settings).await?,
    ))
}
