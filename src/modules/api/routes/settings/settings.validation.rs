use std::collections::{BTreeMap, HashSet};

use super::{ApiError, DeploymentEnvironment, EnvironmentRef, EnvironmentSettings};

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
pub(crate) fn shared_entries(settings: &EnvironmentSettings) -> BTreeMap<String, String> {
    settings
        .environments
        .iter()
        .filter(|environment| environment.reference.scoped_system_id().is_none())
        .map(|environment| {
            (
                environment.reference.key().as_str().to_string(),
                environment.prompt.trim().to_string(),
            )
        })
        .collect()
}

/// Returns the shared entries (no owning System) of the settings, as saved rows.
pub(crate) fn shared_rows(settings: &EnvironmentSettings) -> Vec<DeploymentEnvironment> {
    settings
        .environments
        .iter()
        .filter(|environment| environment.reference.scoped_system_id().is_none())
        .cloned()
        .collect()
}

/// Notice for a save whose shared entries were not written: only owners may change them.
pub(crate) const SHARED_NOT_SAVED: &str = "Shared environments were not saved: only workspace owners can change them. Your System environments were saved.";
