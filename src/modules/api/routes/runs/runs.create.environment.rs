use super::{DeploymentEnvironment, EnvironmentSettings, Run};

/// Selects the concrete System-scoped Environment for a Run.
pub(crate) fn selected_environment<'settings>(
    settings: &'settings EnvironmentSettings,
    run: &Run,
) -> Option<&'settings DeploymentEnvironment> {
    run.environment.as_ref().and_then(|reference| {
        settings
            .environments
            .iter()
            .find(|environment| environment.reference == *reference)
    })
}
