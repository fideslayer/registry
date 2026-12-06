use axum::http::HeaderMap;

use super::{ApiError, AppState, Arc, EnvironmentSettings, Json, State};
use crate::modules::api::service::settings_service::{
    replace_environment_settings, visible_environment_settings,
};

/// Loads predefined system environment settings.
#[utoipa::path(
    get,
    path = "/api/v1/settings/environments",
    responses((status = 200, description = "Environment settings", body = EnvironmentSettings))
)]
pub(crate) async fn get_environment_settings(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
) -> Result<Json<EnvironmentSettings>, ApiError> {
    Ok(Json(visible_environment_settings(&state, &headers).await?))
}

/// Replaces predefined system environment settings.
#[utoipa::path(
    put,
    path = "/api/v1/settings/environments",
    request_body = EnvironmentSettings,
    responses((status = 200, description = "Updated environment settings", body = EnvironmentSettings))
)]
pub(crate) async fn update_environment_settings(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Json(settings): Json<EnvironmentSettings>,
) -> Result<Json<EnvironmentSettings>, ApiError> {
    Ok(Json(
        replace_environment_settings(&state, &headers, settings).await?,
    ))
}

#[path = "settings.validation_store.rs"]
/// Stored "not applicable" switch and owner check.
pub(crate) mod validation_store;
#[path = "settings.validation_toggle.rs"]
/// Workspace "not applicable" validation switch handlers.
pub(crate) mod validation_toggle;
