use std::collections::BTreeMap;

use axum::http::HeaderMap;

use super::{
    load_environment_settings, save_environment_settings, ApiError, AppState, EnvironmentSettings,
};
use crate::modules::api::service::user_management::authenticated_principal;

/// Loads the shared testing-environment lookup for an authenticated caller.
pub(crate) async fn visible_environment_settings(
    state: &AppState,
    headers: &HeaderMap,
) -> Result<EnvironmentSettings, ApiError> {
    authenticated_principal(headers, &state.client, &state.settings.user_management).await?;
    state.with_db(load_environment_settings)
}

/// Validates and persists the shared testing-environment lookup for an authenticated caller.
pub(crate) async fn replace_environment_settings(
    state: &AppState,
    headers: &HeaderMap,
    settings: EnvironmentSettings,
) -> Result<EnvironmentSettings, ApiError> {
    authenticated_principal(headers, &state.client, &state.settings.user_management).await?;
    let normalized = validate_environment_settings(settings)?;
    state.with_db(|db| save_environment_settings(db, &normalized))?;
    Ok(normalized)
}

/// Validates and normalizes a literal environment-to-testing-location map.
pub(crate) fn validate_environment_settings(
    settings: EnvironmentSettings,
) -> Result<EnvironmentSettings, ApiError> {
    let mut errors = Vec::new();
    let mut environments = BTreeMap::new();
    for (key, prompt) in settings {
        let key = key.trim().to_string();
        let prompt = prompt.trim().to_string();
        if key.is_empty() {
            errors.push("environment key is required".to_string());
        }
        if prompt.is_empty() {
            errors.push("environment prompt is required".to_string());
        }
        if key.is_empty() || prompt.is_empty() {
            continue;
        }
        if environments.insert(key.clone(), prompt).is_some() {
            errors.push(format!(
                "environment key '{key}' is duplicated after trimming"
            ));
        }
    }
    if errors.is_empty() {
        Ok(environments)
    } else {
        Err(ApiError::BadRequest(errors.join("; ")))
    }
}
