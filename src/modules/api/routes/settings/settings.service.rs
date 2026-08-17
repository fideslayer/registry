use axum::http::HeaderMap;

use super::{
    can_view_system, load_environment_settings, require_system_action, save_environment_settings,
    ApiError, AppState, DeploymentEnvironment, EnvironmentSettings,
};
use crate::modules::api::service::flows_route_service::access_policy::SystemAction;

/// Lists deployment Environments visible to the request principal.
pub(crate) async fn visible_environment_settings(
    state: &AppState,
    headers: &HeaderMap,
) -> Result<EnvironmentSettings, ApiError> {
    let settings = state.with_db(load_environment_settings)?;
    let mut environments = Vec::new();
    for environment in settings.environments {
        if can_view_system(state, headers, environment.reference.system_id()).await? {
            environments.push(environment);
        }
    }
    Ok(EnvironmentSettings { environments })
}

/// Validates, authorizes, and persists replacement deployment Environments.
pub(crate) async fn replace_environment_settings(
    state: &AppState,
    headers: &HeaderMap,
    settings: EnvironmentSettings,
) -> Result<EnvironmentSettings, ApiError> {
    let normalized = validate_environment_settings(settings)?;
    for environment in &normalized.environments {
        require_system_action(
            state,
            headers,
            environment.reference.system_id(),
            SystemAction::ManageEnvironments,
        )
        .await?;
    }
    state.with_db(|db| save_environment_settings(db, &normalized))?;
    Ok(normalized)
}

/// Validates and normalizes deployment Environment settings before persistence.
pub(crate) fn validate_environment_settings(
    settings: EnvironmentSettings,
) -> Result<EnvironmentSettings, ApiError> {
    let mut errors = Vec::new();
    let mut environments = Vec::new();
    for environment in settings.environments {
        let prompt = environment.prompt.trim().to_string();
        if prompt.is_empty() {
            errors.push("prompt is required".to_string());
            continue;
        }
        if environments
            .iter()
            .any(|candidate: &DeploymentEnvironment| candidate.reference == environment.reference)
        {
            errors.push(format!(
                "environment '{}' is duplicated for system '{}'",
                environment.reference.key(),
                environment.reference.system_id()
            ));
            continue;
        }
        environments.push(DeploymentEnvironment {
            reference: environment.reference,
            system_name: environment
                .system_name
                .as_deref()
                .map(str::trim)
                .filter(|value| !value.is_empty())
                .map(ToString::to_string),
            prompt,
        });
    }
    if errors.is_empty() {
        Ok(EnvironmentSettings { environments })
    } else {
        Err(ApiError::BadRequest(errors.join("; ")))
    }
}
