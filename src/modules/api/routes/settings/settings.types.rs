use serde::{Deserialize, Serialize};

use super::{DeploymentEnvironment, EnvironmentRef};

/// Shared environment prompt settings for product runs.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize, utoipa::ToSchema)]
pub(crate) struct EnvironmentSettings {
    /// Registry-owned deployment Environments, each scoped to its owning System.
    #[serde(default)]
    pub(crate) environments: Vec<DeploymentEnvironment>,
}

impl Default for EnvironmentSettings {
    fn default() -> Self {
        Self {
            environments: vec![
                DeploymentEnvironment {
                    reference: EnvironmentRef::parse(
                        "00000000-0000-0000-0000-000000000001",
                        "prod",
                    )
                    .expect("static environment reference"),
                    system_name: Some("Primary website".to_string()),
                    prompt: "Use the production release-owner target at https://app.x.com."
                        .to_string(),
                },
                DeploymentEnvironment {
                    reference: EnvironmentRef::parse(
                        "00000000-0000-0000-0000-000000000001",
                        "staging",
                    )
                    .expect("static environment reference"),
                    system_name: Some("Primary website".to_string()),
                    prompt: "Use the staging target at https://stg.x.com with seeded data."
                        .to_string(),
                },
            ],
        }
    }
}
