use crate::modules::api::service::{ApiError, DeploymentEnvironment};

#[cfg(test)]
#[path = "workspaces.import.environments_tests.rs"]
mod tests;

/// Reconciles an Environment without transferring ownership between Systems.
///
/// Shared entries belong to no System, so only System-scoped entries are matched.
pub(super) fn merge_imported_environment(
    environments: &mut Vec<DeploymentEnvironment>,
    environment: &DeploymentEnvironment,
) -> Result<(), ApiError> {
    if let Some(existing) = environments.iter_mut().find(|entry| {
        entry.reference.scoped_system_id().is_some()
            && entry.reference.key() == environment.reference.key()
    }) {
        if existing.reference != environment.reference {
            return Err(ApiError::Conflict("environment belongs to another System".to_string()));
        }
        existing.clone_from(environment);
    } else {
        environments.push(environment.clone());
    }
    Ok(())
}
