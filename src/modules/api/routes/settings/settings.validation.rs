use std::collections::HashSet;

use crate::modules::api::service::{
    ApiError, DeploymentEnvironment, EnvironmentRef, EnvironmentSettings,
};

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
