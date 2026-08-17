use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use super::{EnvironmentKey, SystemEnvironment};
use crate::modules::api::service::flows_route_service::access_policy::SystemAccessPolicy;

/// Shared environment prompt settings for product runs.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize, utoipa::ToSchema)]
pub(crate) struct EnvironmentSettings {
    /// Registry-owned deployment environments keyed by their canonical typed
    /// identifier. The keys identify application targets, not runtimes.
    #[serde(default)]
    pub(crate) environments: BTreeMap<EnvironmentKey, SystemEnvironment>,
}

impl Default for EnvironmentSettings {
    fn default() -> Self {
        let mut environments = BTreeMap::new();
        environments.insert(
            EnvironmentKey::parse("prod").expect("static environment key"),
            SystemEnvironment {
                system_id: Some("primary-website".to_string()),
                system_name: Some("Primary website".to_string()),
                prompt: "Use the production release-owner target at https://app.x.com.".to_string(),
                access_policy: Some(SystemAccessPolicy::default_for_workspace("default")),
            },
        );
        environments.insert(
            EnvironmentKey::parse("staging").expect("static environment key"),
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
