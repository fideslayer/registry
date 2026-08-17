use axum::http::HeaderMap;

use super::{ApiError, AppState, Arc, EnvironmentSettings, Json, State};
use crate::modules::api::service::settings_service::{
    replace_environment_settings, visible_environment_settings,
};

/// Loads the shared testing-environment lookup for an authenticated caller.
#[utoipa::path(
    get,
    path = "/api/v1/environments",
    responses((status = 200, description = "Testing environment map", body = EnvironmentSettings))
)]
pub(crate) async fn get_environment_settings(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
) -> Result<Json<EnvironmentSettings>, ApiError> {
    Ok(Json(visible_environment_settings(&state, &headers).await?))
}

/// Replaces the shared testing-environment lookup for an authenticated caller.
#[utoipa::path(
    put,
    path = "/api/v1/environments",
    request_body = EnvironmentSettings,
    responses((status = 200, description = "Updated testing environment map", body = EnvironmentSettings))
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
