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

#[expect(
    clippy::missing_trait_methods,
    reason = "Serde's default in-place implementation is sufficient for this validated newtype"
)]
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
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}
