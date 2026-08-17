use std::collections::BTreeMap;

use axum::http::HeaderMap;

use super::{
    load_environment_settings, require_workspace_prompt_library_action, save_environment_settings,
    ApiError, AppState, EnvironmentSettings,
};

/// Loads the authenticated caller's workspace prompt library.
pub(crate) async fn visible_environment_settings(
    state: &AppState,
    headers: &HeaderMap,
    workspace_id: &str,
) -> Result<EnvironmentSettings, ApiError> {
    let workspace_id = required_workspace_id(workspace_id)?;
    require_workspace_prompt_library_action(state, headers, &workspace_id, "read").await?;
    state.with_db(|db| load_environment_settings(db, &workspace_id))
}

/// Validates, authorizes, and persists a replacement workspace prompt library.
pub(crate) async fn replace_environment_settings(
    state: &AppState,
    headers: &HeaderMap,
    workspace_id: &str,
    settings: EnvironmentSettings,
) -> Result<EnvironmentSettings, ApiError> {
    let workspace_id = required_workspace_id(workspace_id)?;
    require_workspace_prompt_library_action(state, headers, &workspace_id, "write").await?;
    let normalized = validate_environment_settings(settings)?;
    state.with_db(|db| save_environment_settings(db, &workspace_id, &normalized))?;
    Ok(normalized)
}

/// Validates and normalizes a literal environment-to-prompt map before persistence.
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

fn required_workspace_id(workspace_id: &str) -> Result<String, ApiError> {
    let workspace_id = workspace_id.trim();
    if workspace_id.is_empty() {
        return Err(ApiError::BadRequest("workspace_id is required".to_string()));
    }
    Ok(workspace_id.to_string())
}
