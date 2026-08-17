use serde::{Deserialize, Serialize};

use super::environment_key::EnvironmentKey;

#[cfg(test)]
#[path = "environment.ref_tests.rs"]
mod tests;

/// Canonical Registry-owned reference to one System-scoped deployment environment.
///
/// This reference is intentionally distinct from the agent execution layer.
#[derive(Debug, Clone, Eq, PartialEq, Serialize, Deserialize, utoipa::ToSchema)]
pub struct EnvironmentRef {
    /// Stable owning System identifier.
    system_id: String,
    /// Canonical deployment environment identifier within the owning System.
    key: EnvironmentKey,
}

impl EnvironmentRef {
    /// Parses a System-scoped deployment environment reference.
    pub(crate) fn parse(
        system_id: impl Into<String>,
        key: impl Into<String>,
    ) -> Result<Self, String> {
        let system_id = uuid::Uuid::parse_str(system_id.into().trim())
            .map_err(|_| "system_id must be a UUID".to_string())?
            .to_string();
        Ok(Self {
            system_id,
            key: EnvironmentKey::parse(key)?,
        })
    }

    /// Returns the stable owning System identifier.
    pub(crate) fn system_id(&self) -> &str {
        &self.system_id
    }

    /// Returns the canonical deployment Environment key.
    pub(crate) fn key(&self) -> &EnvironmentKey {
        &self.key
    }
}

/// Registry-owned deployment Environment configuration.
#[derive(Debug, Clone, Eq, PartialEq, Serialize, Deserialize, utoipa::ToSchema)]
pub struct DeploymentEnvironment {
    /// Canonical System-scoped Environment identity.
    pub(crate) reference: EnvironmentRef,
    /// Optional display name for the owning System.
    pub(crate) system_name: Option<String>,
    /// Reusable agent instruction for this deployment target.
    pub(crate) prompt: String,
}

impl DeploymentEnvironment {
    /// Creates a deployment Environment with no display-name projection.
    pub(crate) fn new(reference: EnvironmentRef, prompt: String) -> Self {
        Self {
            reference,
            system_name: None,
            prompt,
        }
    }
}
