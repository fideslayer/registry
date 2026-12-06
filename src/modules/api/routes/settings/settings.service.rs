use std::collections::BTreeSet;

use axum::http::HeaderMap;

use super::{
    can_view_system, load_environment_settings, normalized_system_id, require_system_action,
    save_environment_settings, ApiError, AppState, DeploymentEnvironment, EnvironmentRef,
    EnvironmentSettings,
};
#[path = "settings.validation.rs"]
/// Validates and normalizes environment settings.
mod settings_validation;
use settings_validation::shared_entries;
pub(crate) use settings_validation::validate_environment_settings;
use crate::modules::api::service::flows_route_service::access_policy::SystemAction;
#[path = "settings.shared_access.rs"]
/// Decides who may write shared environments and what a save reports.
mod settings_shared_access;
use settings_shared_access::{caller_can_write_shared, pick_shared_rows};
use super::settings_types::EnvironmentSettingsSaved;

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
) -> Result<EnvironmentSettingsSaved, ApiError> {
    let mut normalized = validate_environment_settings(settings)?;
    for environment in &normalized.environments {
        if let Some(system_id) = environment.reference.scoped_system_id() {
            let system_id = normalized_system_id(system_id)?;
            require_system_action(state, headers, &system_id, SystemAction::ManageEnvironments)
                .await?;
        }
    }
    let stored = state.with_db(load_environment_settings)?;
    // A PUT replaces every System's rows, so the caller must manage each System it drops.
    let kept: BTreeSet<&str> = normalized
        .environments
        .iter()
        .filter_map(|environment| environment.reference.scoped_system_id())
        .collect();
    for environment in &stored.environments {
        if let Some(system_id) = environment.reference.scoped_system_id() {
            if !kept.contains(system_id) {
                require_system_action(state, headers, system_id, SystemAction::ManageEnvironments)
                    .await?;
            }
        }
    }
    let changed = shared_entries(&normalized) != shared_entries(&stored);
    let may_write = changed && caller_can_write_shared(state, headers).await?;
    let (shared, notices) = pick_shared_rows(&normalized, &stored, may_write);
    normalized
        .environments
        .retain(|environment| environment.reference.scoped_system_id().is_some());
    normalized.environments.extend(shared);
    state.with_db(|db| save_environment_settings(db, &normalized))?;
    Ok(EnvironmentSettingsSaved {
        environments: normalized.environments,
        notices,
    })
}
