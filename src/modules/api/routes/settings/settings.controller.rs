use axum::{extract::Query as QueryParams, http::HeaderMap};
use serde::Deserialize;

use super::{ApiError, AppState, Arc, EnvironmentSettings, Json, State};
use super::settings_types::EnvironmentSettingsSaved;
use crate::modules::api::service::settings_service::{
    replace_environment_settings, visible_environment_settings,
};

/// The workspace whose shared default environments a request reads or writes.
#[derive(Deserialize)]
pub(crate) struct WorkspaceQuery {
    /// Workspace identifier.
    workspace_id: String,
}

/// Loads a workspace's predefined environment settings: its System environments and shared defaults.
#[utoipa::path(
    get,
    path = "/api/v1/settings/environments",
    params(("workspace_id" = String, Query, description = "Workspace identifier")),
    responses((status = 200, description = "Environment settings", body = EnvironmentSettings))
)]
pub(crate) async fn get_environment_settings(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    QueryParams(query): QueryParams<WorkspaceQuery>,
) -> Result<Json<EnvironmentSettings>, ApiError> {
    Ok(Json(
        visible_environment_settings(&state, &headers, &query.workspace_id).await?,
    ))
}

/// Replaces a workspace's predefined environment settings. Only its owners change shared defaults.
#[utoipa::path(
    put,
    path = "/api/v1/settings/environments",
    params(("workspace_id" = String, Query, description = "Workspace identifier")),
    request_body = EnvironmentSettings,
    responses((status = 200, description = "Updated environment settings", body = EnvironmentSettingsSaved))
)]
pub(crate) async fn update_environment_settings(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    QueryParams(query): QueryParams<WorkspaceQuery>,
    Json(settings): Json<EnvironmentSettings>,
) -> Result<Json<EnvironmentSettingsSaved>, ApiError> {
    Ok(Json(
        replace_environment_settings(&state, &headers, &query.workspace_id, settings).await?,
    ))
}

#[path = "settings.validation_store.rs"]
/// Stored "not applicable" switch and owner check.
pub(crate) mod validation_store;
#[path = "settings.validation_toggle.rs"]
/// Workspace "not applicable" validation switch handlers.
pub(crate) mod validation_toggle;
