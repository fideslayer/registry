use serde::{Deserialize, Serialize};

use super::{DeploymentEnvironment, EnvironmentRef};

/// Shared environment prompt settings for product runs.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize, utoipa::ToSchema)]
pub(crate) struct EnvironmentSettings {
    /// Predefined System-scoped deployment Environments.
    #[serde(default)]
    pub(crate) environments: Vec<DeploymentEnvironment>,
}

impl EnvironmentSettings {
    /// Resolves a System-scoped reference from its System's own list, else from the shared list.
    pub(crate) fn resolve(&self, reference: &EnvironmentRef) -> Option<&DeploymentEnvironment> {
        let system_id = reference.scoped_system_id()?;
        let system_has_entries = self
            .environments
            .iter()
            .any(|environment| environment.reference.scoped_system_id() == Some(system_id));
        let scope = system_has_entries.then_some(system_id);
        self.environments.iter().find(|environment| {
            environment.reference.scoped_system_id() == scope
                && environment.reference.key() == reference.key()
        })
    }
}

impl Default for EnvironmentSettings {
    fn default() -> Self {
        let system_id = "00000000-0000-0000-0000-000000000001";
        let environments = vec![
            DeploymentEnvironment {
                reference: EnvironmentRef::parse(system_id, "prod")
                    .expect("default prod environment reference"),
                system_name: Some("Primary website".to_string()),
                prompt: "Use the production release-owner target at https://app.x.com.".to_string(),
            },
            DeploymentEnvironment {
                reference: EnvironmentRef::parse(system_id, "staging")
                    .expect("default staging environment reference"),
                system_name: Some("Primary website".to_string()),
                prompt: "Use the staging target at https://stg.x.com with seeded data.".to_string(),
            },
        ];
        Self { environments }
    }
}

/// The saved environment list, with a notice for any part that was not saved.
#[derive(Clone, Debug, Serialize, utoipa::ToSchema)]
pub(crate) struct EnvironmentSettingsSaved {
    /// Environments as saved, shared entries included.
    pub(crate) environments: Vec<DeploymentEnvironment>,
    /// Plain-language notices, such as shared entries that were not saved.
    pub(crate) notices: Vec<String>,
}
