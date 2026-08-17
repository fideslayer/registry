use std::{borrow::Borrow, fmt};

use serde::{Deserialize, Serialize};

#[cfg(test)]
#[path = "environment.key_tests.rs"]
mod tests;

/// Canonical Registry-owned deployment environment identifier.
///
/// The key identifies the application deployment under test (for example,
/// `dev1`, `staging`, or `prod`), never an agent execution layer.
#[derive(Debug, Clone, Eq, Hash, Ord, PartialEq, PartialOrd, Serialize, utoipa::ToSchema)]
#[serde(transparent)]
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

impl fmt::Display for EnvironmentKey {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.as_str())
    }
}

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
}
