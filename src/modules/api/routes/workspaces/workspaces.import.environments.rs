use crate::modules::api::service::{ApiError, DeploymentEnvironment};

/// Adds an import Environment or rejects a conflicting prompt for the same reference.
pub(super) fn merge_imported_environment(
    environments: &mut Vec<DeploymentEnvironment>,
    environment: &DeploymentEnvironment,
) -> Result<(), ApiError> {
    if environments.iter().any(|existing| {
        existing.reference == environment.reference && existing.prompt != environment.prompt
    }) {
        return Err(ApiError::BadRequest(format!(
            "environment '{}:{}' already exists with different prompt",
            environment.reference.system_id(),
            environment.reference.key().as_str()
        )));
    }
    if environments
        .iter()
        .all(|existing| existing.reference != environment.reference)
    {
        environments.push(environment.clone());
    }
    Ok(())
}
