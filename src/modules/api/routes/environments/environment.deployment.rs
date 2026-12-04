use serde::{Deserialize, Serialize};

use super::EnvironmentRef;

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
