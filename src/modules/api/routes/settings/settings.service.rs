use std::collections::{BTreeMap, HashSet};

use axum::http::HeaderMap;

use super::{
    can_view_system, load_environment_settings, normalized_system_id, require_system_action,
    save_environment_settings, ApiError, AppState, DeploymentEnvironment, EnvironmentRef,
    EnvironmentSettings,
};
use crate::modules::api::service::flows_route_service::access_policy::SystemAction;

/// Lists environment settings visible to the request principal.
pub(crate) async fn visible_environment_settings(
    state: &AppState,
    headers: &HeaderMap,
) -> Result<EnvironmentSettings, ApiError> {
    let settings = state.with_db(load_environment_settings)?;
    let mut environments = Vec::new();
    for environment in settings.environments {
        let visible = match environment.reference.scoped_system_id() {
            Some(system_id) => {
                let system_id = normalized_system_id(system_id)?;
                can_view_system(state, headers, &system_id).await?
            }
            None => true,
        };
        if visible {
            environments.push(environment);
        }
    }
    Ok(EnvironmentSettings { environments })
}

/// Validates, authorizes, and persists replacement environment settings.
pub(crate) async fn replace_environment_settings(
    state: &AppState,
    headers: &HeaderMap,
    settings: EnvironmentSettings,
) -> Result<EnvironmentSettings, ApiError> {
    let normalized = validate_environment_settings(settings)?;
    for environment in &normalized.environments {
        if let Some(system_id) = environment.reference.scoped_system_id() {
            let system_id = normalized_system_id(system_id)?;
            require_system_action(state, headers, &system_id, SystemAction::ManageEnvironments)
                .await?;
        }
    }
    let stored = state.with_db(load_environment_settings)?;
    if shared_entries(&normalized) != shared_entries(&stored) {
        // Shared entries need the workspace-owner rule, which lands in the next part.
        return Err(ApiError::BadRequest(
            "shared environments cannot be changed yet".to_string(),
        ));
    }
    state.with_db(|db| save_environment_settings(db, &normalized))?;
    Ok(normalized)
}

/// Validates and normalizes environment settings before persistence.
pub(crate) fn validate_environment_settings(
    settings: EnvironmentSettings,
) -> Result<EnvironmentSettings, ApiError> {
    let mut errors = Vec::new();
    let mut shared_keys = HashSet::new();
    let mut environments = Vec::with_capacity(settings.environments.len());
    for environment in settings.environments {
        let prompt = environment.prompt.trim().to_string();
        if prompt.is_empty() {
            errors.push("prompt is required".to_string());
        }
        if prompt.is_empty() {
            continue;
        }
        let system_name = environment
            .system_name
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(ToString::to_string);
        let reference = EnvironmentRef::parse_scoped(
            environment.reference.scoped_system_id().map(ToString::to_string),
            environment.reference.key().as_str(),
        )
        .map_err(ApiError::BadRequest)?;
        if reference.scoped_system_id().is_none()
            && !shared_keys.insert(reference.key().as_str().to_string())
        {
            errors.push(format!(
                "shared environment '{}' is duplicated",
                reference.key().as_str()
            ));
        }
        environments.push(DeploymentEnvironment {
            reference,
            system_name,
            prompt,
        });
    }
    if errors.is_empty() {
        Ok(EnvironmentSettings { environments })
    } else {
        Err(ApiError::BadRequest(errors.join("; ")))
    }
}

/// Returns the shared entries keyed by environment key, for comparing saves.
fn shared_entries(settings: &EnvironmentSettings) -> BTreeMap<String, String> {
    settings
        .environments
        .iter()
        .filter(|environment| environment.reference.scoped_system_id().is_none())
        .map(|environment| {
            (
                environment.reference.key().as_str().to_string(),
                environment.prompt.clone(),
            )
        })
        .collect()
}
