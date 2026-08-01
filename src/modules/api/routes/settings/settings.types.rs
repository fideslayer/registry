use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use super::{EnvironmentRuntime, FlowEnvironment};
use crate::modules::api::service::flows_route_service::access_policy::SystemAccessPolicy;

/// Shared environment prompt settings for dogfood runs.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub(crate) struct EnvironmentSettings {
    /// Predefined environment prompts keyed by stable environment name.
    #[serde(default)]
    pub(crate) environments: BTreeMap<String, FlowEnvironment>,
}

impl Default for EnvironmentSettings {
    fn default() -> Self {
        let mut environments = BTreeMap::new();
        environments.insert(
            "prod".to_string(),
            FlowEnvironment {
                system_name: Some("Primary website".to_string()),
                runtime: EnvironmentRuntime::default(),
                access_policy: Some(SystemAccessPolicy::default_for_workspace("default")),
                initial_prompt: "Run against https://app.x.com using production release-owner data."
                    .to_string(),
            },
        );
        environments.insert(
            "staging".to_string(),
            FlowEnvironment {
                system_name: Some("Primary website".to_string()),
                runtime: EnvironmentRuntime::default(),
                access_policy: Some(SystemAccessPolicy::default_for_workspace("default")),
                initial_prompt: "Run against https://stg.x.com using staging seeded data."
                    .to_string(),
            },
        );
        Self { environments }
    }
}
