use crate::modules::api::service::{ApiError, DeploymentEnvironment};

/// Reconciles an Environment without transferring ownership between Systems.
pub(super) fn merge_imported_environment(
    environments: &mut Vec<DeploymentEnvironment>,
    environment: &DeploymentEnvironment,
) -> Result<(), ApiError> {
    if let Some(existing) = environments.iter_mut().find(|entry| entry.reference.key() == environment.reference.key()) {
        if existing.reference != environment.reference {
            return Err(ApiError::Conflict("environment belongs to another System".to_string()));
        }
        existing.clone_from(environment);
    } else {
        environments.push(environment.clone());
    }
    Ok(())
}
