use super::{ApiError, EnvironmentRef, EnvironmentSettings};

/// Validates the configured System Environment selected for grouped runs.
pub(crate) fn validate_selected_environment(
    settings: &EnvironmentSettings,
    reference: &EnvironmentRef,
) -> Result<EnvironmentRef, ApiError> {
    let environment = settings
        .environments
        .iter()
        .find(|environment| environment.reference == *reference)
        .ok_or_else(|| {
            ApiError::BadRequest(format!(
                "system environment '{}:{}' is not configured",
                reference.scoped_system_id().unwrap_or_default(),
                reference.key().as_str()
            ))
        })?;
    if environment.prompt.trim().is_empty() {
        return Err(ApiError::BadRequest(format!(
            "system environment '{}:{}' is missing prompt",
            reference.scoped_system_id().unwrap_or_default(),
            reference.key().as_str()
        )));
    }
    Ok(environment.reference.clone())
}
