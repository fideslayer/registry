use std::borrow::Borrow;

use serde::{Deserialize, Serialize};

#[cfg(test)]
#[path = "flows.shared_tests.rs"]
mod tests;

#[derive(Debug, Clone, Serialize, Deserialize, utoipa::ToSchema)]
/// Flow data used by the product API server.
pub struct Flow {
    /// Id value for this API data type.
    pub(crate) id: String,
    /// Owning System id. Product authorization is scoped to this shared System resource.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) system_id: Option<String>,
    /// Name value for this API data type.
    pub(crate) name: String,
    /// Reusable instruction that defines the user journey to validate.
    #[serde(default, alias = "goal")]
    pub(crate) skill: String,
    /// Created at value for this API data type.
    pub(crate) created_at: String,
}

#[derive(Debug, Clone, Eq, Hash, Ord, PartialEq, PartialOrd, Serialize, utoipa::ToSchema)]
#[serde(transparent)]
/// Canonical Registry-owned deployment environment identifier.
///
/// The key identifies the application deployment under test (for example,
/// `dev1`, `staging`, or `prod`), never an agent execution layer.
pub struct EnvironmentKey(String);

impl EnvironmentKey {
    /// Parses a non-blank deployment environment identifier.
    pub(crate) fn parse(value: impl Into<String>) -> Result<Self, String> {
        let value = value.into().trim().to_string();
        if value.is_empty() {
            return Err("environment_key is required".to_string());
        }
        Ok(Self(value))
    }

    /// Returns the stable string value used in persisted compatibility fields.
    pub(crate) fn as_str(&self) -> &str {
        &self.0
    }
}

impl<'de> Deserialize<'de> for EnvironmentKey {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        Self::parse(String::deserialize(deserializer)?).map_err(serde::de::Error::custom)
    }
}

impl Borrow<str> for EnvironmentKey {
    fn borrow(&self) -> &str {
        self.as_str()
    }
}

impl std::fmt::Display for EnvironmentKey {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(self.as_str())
    }
}

#[derive(Debug, Clone, Eq, PartialEq, Serialize, Deserialize)]
/// Named System environment startup instruction.
pub struct SystemEnvironment {
    /// Stable persisted System identifier used for authorization and relations.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) system_id: Option<String>,
    /// Product system this environment belongs to, for example a managed website.
    ///
    /// This is a backward-compatible display projection, not an authorization key.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) system_name: Option<String>,
    /// Reusable instruction that tells the agent which target and conditions to test.
    #[serde(alias = "initial_prompt")]
    pub(crate) prompt: String,
    /// Attribute-based access policy for this System boundary.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) access_policy: Option<SystemAccessPolicy>,
}

#[path = "flows.access.rs"]
pub(crate) mod access_policy;
pub(crate) use access_policy::SystemAccessPolicy;

#[derive(Debug, Deserialize, utoipa::ToSchema)]
/// Update flow request data used by the product API server.
pub struct UpdateFlowRequest {
    /// Human-readable Flow name.
    #[schema(min_length = 1)]
    pub(crate) name: String,
    /// Reusable instruction the Flow validates.
    #[schema(min_length = 1)]
    pub(crate) skill: String,
}

#[derive(Debug, Deserialize)]
/// Create flow request data used by the product API server.
pub struct CreateFlowRequest {
    /// Owning System id for this Flow.
    pub(crate) system_id: Option<String>,
    /// Name value for this API data type.
    pub(crate) name: Option<String>,
    /// Reusable instruction that defines the user journey to validate.
    pub(crate) skill: String,
}
