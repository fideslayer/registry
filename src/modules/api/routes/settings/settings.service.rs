use axum::http::HeaderMap;

use super::{
    can_view_system, load_environment_settings, normalized_system_id, require_system_action,
    save_environment_settings, ApiError, AppState, EnvironmentSettings,
};
use crate::modules::api::service::flows_route_service::access_policy::SystemAction;
use crate::modules::api::service::systems_repository::load_systems;

#[path = "settings.validation.rs"]
/// Validates and normalizes environment settings before persistence.
mod validation;
pub(crate) use validation::validate_environment_settings;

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
    if normalized
        .environments
        .iter()
        .any(|environment| environment.reference.scoped_system_id().is_none())
    {
        // Shared entries belong to no System, so writing them needs rights on every System.
        for system in load_systems(state)? {
            require_system_action(state, headers, &system.id, SystemAction::ManageEnvironments)
                .await?;
        }
    }
    state.with_db(|db| save_environment_settings(db, &normalized))?;
    Ok(normalized)
}
