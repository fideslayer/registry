use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use super::SystemEnvironment;
use crate::modules::api::service::flows_route_service::access_policy::SystemAccessPolicy;

/// Shared environment prompt settings for product runs.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize, utoipa::ToSchema)]
pub(crate) struct EnvironmentSettings {
    /// Predefined environment prompts keyed by stable environment name.
    #[serde(default)]
    pub(crate) environments: BTreeMap<String, SystemEnvironment>,
}

impl Default for EnvironmentSettings {
    fn default() -> Self {
        let mut environments = BTreeMap::new();
        environments.insert(
            "prod".to_string(),
            SystemEnvironment {
                system_id: Some("primary-website".to_string()),
                system_name: Some("Primary website".to_string()),
                prompt: "Use the production release-owner target at https://app.x.com.".to_string(),
                access_policy: Some(SystemAccessPolicy::default_for_workspace("default")),
            },
        );
        environments.insert(
            "staging".to_string(),
            SystemEnvironment {
                system_id: Some("primary-website".to_string()),
                system_name: Some("Primary website".to_string()),
                prompt: "Use the staging target at https://stg.x.com with seeded data.".to_string(),
                access_policy: Some(SystemAccessPolicy::default_for_workspace("default")),
            },
        );
        Self { environments }
    }
}
