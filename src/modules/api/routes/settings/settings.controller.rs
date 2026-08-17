use axum::{extract::Path, http::HeaderMap};

use super::{ApiError, AppState, Arc, EnvironmentSettings, Json, State};
use crate::modules::api::service::settings_service::{
    replace_environment_settings, visible_environment_settings,
};

/// Loads literal environment prompts for one authorized Workspace.
#[utoipa::path(
    get,
    path = "/api/v1/workspaces/{workspace_id}/environment-prompts",
    params(("workspace_id" = String, Path, description = "Workspace identifier")),
    responses((status = 200, description = "Workspace environment prompt map", body = EnvironmentSettings))
)]
pub(crate) async fn get_environment_settings(
    State(state): State<Arc<AppState>>,
    Path(workspace_id): Path<String>,
    headers: HeaderMap,
) -> Result<Json<EnvironmentSettings>, ApiError> {
    Ok(Json(
        visible_environment_settings(&state, &headers, &workspace_id).await?,
    ))
}

/// Replaces literal environment prompts for one authorized Workspace.
#[utoipa::path(
    put,
    path = "/api/v1/workspaces/{workspace_id}/environment-prompts",
    params(("workspace_id" = String, Path, description = "Workspace identifier")),
    request_body = EnvironmentSettings,
    responses((status = 200, description = "Updated workspace environment prompt map", body = EnvironmentSettings))
)]
pub(crate) async fn update_environment_settings(
    State(state): State<Arc<AppState>>,
    Path(workspace_id): Path<String>,
    headers: HeaderMap,
    Json(settings): Json<EnvironmentSettings>,
) -> Result<Json<EnvironmentSettings>, ApiError> {
    Ok(Json(
        replace_environment_settings(&state, &headers, &workspace_id, settings).await?,
    ))
}
