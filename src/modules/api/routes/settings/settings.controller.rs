use axum::http::HeaderMap;

use super::{ApiError, AppState, Arc, EnvironmentSettings, Json, State};
use crate::modules::api::service::settings_service::{
    replace_environment_settings, visible_environment_settings,
};

/// Loads predefined system environment settings.
pub(crate) async fn get_environment_settings(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
) -> Result<Json<EnvironmentSettings>, ApiError> {
    Ok(Json(visible_environment_settings(&state, &headers).await?))
}

/// Replaces predefined system environment settings.
pub(crate) async fn update_environment_settings(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Json(settings): Json<EnvironmentSettings>,
) -> Result<Json<EnvironmentSettings>, ApiError> {
    Ok(Json(
        replace_environment_settings(&state, &headers, settings).await?,
    ))
}
