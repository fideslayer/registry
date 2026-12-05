use super::{DeploymentEnvironment, EnvironmentSettings, Run};

/// Selects the concrete Environment for a Run from its System's list or the shared list.
pub(crate) fn selected_environment<'settings>(
    settings: &'settings EnvironmentSettings,
    run: &Run,
) -> Option<&'settings DeploymentEnvironment> {
    run.environment
        .as_ref()
        .and_then(|reference| settings.resolve(reference))
}
