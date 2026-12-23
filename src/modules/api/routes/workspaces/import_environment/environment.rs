use super::super::super::export::WorkspaceExportEnvironment;
use crate::modules::api::service::{
    ApiError, DeploymentEnvironment, EnvironmentRef, systems_route::System,
};

/// Materializes one imported Environment for a System.
pub(super) fn imported_environment(
    key: &str,
    environment: &WorkspaceExportEnvironment,
    system: &System,
) -> Result<DeploymentEnvironment, ApiError> {
    if key.trim().is_empty() || environment.prompt.trim().is_empty() {
        return Err(ApiError::BadRequest(
            "environment key and prompt are required".to_string(),
        ));
    }
    Ok(DeploymentEnvironment {
        reference: EnvironmentRef::parse(system.id.clone(), key).map_err(ApiError::BadRequest)?,
        system_name: Some(system.name.clone()),
        prompt: environment.prompt.trim().to_string(),
    })
}
