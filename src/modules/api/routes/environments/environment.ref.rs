use serde::{Deserialize, Serialize};

use super::environment_key::EnvironmentKey;

#[path = "environment.deployment.rs"]
/// Provides the Registry-owned deployment Environment configuration type.
mod deployment_environment;
pub(crate) use deployment_environment::DeploymentEnvironment;

#[cfg(test)]
#[path = "environment.ref_tests.rs"]
mod tests;

/// Canonical Registry-owned reference to one deployment environment.
///
/// A null `system_id` marks a shared default environment owned by no System.
/// This reference is intentionally distinct from the agent execution layer.
#[derive(Debug, Clone, Eq, PartialEq, Serialize, Deserialize, utoipa::ToSchema)]
pub struct EnvironmentRef {
    /// Stable owning System identifier, or `null` for a shared environment.
    system_id: Option<String>,
    /// Canonical deployment environment identifier within the owning System.
    key: EnvironmentKey,
}

impl EnvironmentRef {
    /// Parses a System-scoped deployment environment reference.
    pub(crate) fn parse(
        system_id: impl Into<String>,
        key: impl Into<String>,
    ) -> Result<Self, String> {
        Self::parse_scoped(Some(system_id.into()), key)
    }

    /// Parses a reference that is System-scoped when `system_id` is present, otherwise shared.
    pub(crate) fn parse_scoped(
        system_id: Option<String>,
        key: impl Into<String>,
    ) -> Result<Self, String> {
        let system_id = system_id
            .map(|system_id| {
                uuid::Uuid::parse_str(system_id.trim())
                    .map(|uuid| uuid.to_string())
                    .map_err(|_parse_error| "system_id must be a UUID".to_string())
            })
            .transpose()?;
        Ok(Self {
            system_id,
            key: EnvironmentKey::parse(key)?,
        })
    }

    /// Returns the owning System identifier, or `None` for a shared Environment.
    pub(crate) fn scoped_system_id(&self) -> Option<&str> {
        self.system_id.as_deref()
    }

    /// Returns the canonical deployment Environment key.
    pub(crate) const fn key(&self) -> &EnvironmentKey {
        &self.key
    }
}
