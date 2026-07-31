use super::{
    load_environment_settings, save_environment_settings, ApiError, AppState, Arc,
    EnvironmentSettings, Json, State,
};

/// Loads predefined dogfood environment settings.
pub(crate) async fn get_environment_settings(
    State(state): State<Arc<AppState>>,
) -> Result<Json<EnvironmentSettings>, ApiError> {
    let db = state.lock_db()?;
    Ok(Json(load_environment_settings(&db)?))
}

/// Replaces predefined dogfood environment settings.
pub(crate) async fn update_environment_settings(
    State(state): State<Arc<AppState>>,
    Json(settings): Json<EnvironmentSettings>,
) -> Result<Json<EnvironmentSettings>, ApiError> {
    let normalized = normalize_environment_settings(settings);
    let db = state.lock_db()?;
    save_environment_settings(&db, &normalized)?;
    Ok(Json(normalized))
}

/// Removes blank environment keys and prompts before persisting settings.
fn normalize_environment_settings(settings: EnvironmentSettings) -> EnvironmentSettings {
    let environments = settings
        .environments
        .into_iter()
        .filter(|(key, environment)| {
            !key.trim().is_empty() && !environment.initial_prompt.trim().is_empty()
        })
        .collect();
    EnvironmentSettings { environments }
}
