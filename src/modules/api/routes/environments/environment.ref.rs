use serde::{Deserialize, Serialize};

use super::environment_key::EnvironmentKey;

#[path = "environment.deployment.rs"]
/// Provides the Registry-owned deployment Environment configuration type.
mod deployment_environment;
pub(crate) use deployment_environment::DeploymentEnvironment;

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
            .map_err(|_parse_error| "system_id must be a UUID".to_string())?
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

    /// Returns the owning System identifier, or `None` for a shared Environment.
    #[expect(
        clippy::unnecessary_wraps,
        reason = "None is reserved for shared Environments that this reference does not yet model"
    )]
    pub(crate) fn scoped_system_id(&self) -> Option<&str> {
        Some(&self.system_id)
    }

    /// Returns the canonical deployment Environment key.
    pub(crate) const fn key(&self) -> &EnvironmentKey {
        &self.key
    }
}
