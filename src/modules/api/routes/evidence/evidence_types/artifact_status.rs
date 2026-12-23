use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
/// Evidence artifact status data used by the product API server.
pub enum EvidenceArtifactStatus {
    /// Required evidence artifact is present.
    Ready,
    /// Optional or debug artifacts are missing or degraded.
    Warning,
    /// Required review evidence is missing.
    Blocked,
    /// Required evidence artifact is not present.
    Missing,
    /// Evidence artifact does not apply to this flow.
    NotApplicable,
}
