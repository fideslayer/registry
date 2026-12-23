use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
/// Requirement level for a durable artifact reference.
pub enum ArtifactRequirementLevel {
    /// Artifact is required for a reviewable run.
    Required,
    /// Artifact is required only when the Report cites it or policy asks for it.
    Conditional,
    /// Artifact is useful debug context but not required for reviewability.
    Optional,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
/// Product purpose for a durable artifact reference.
pub enum ArtifactPurpose {
    /// Artifact is part of the review contract.
    Review,
    /// Artifact is debug-only evidence.
    Debug,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
/// Retention state for artifact bytes.
pub enum ArtifactRetentionStatus {
    /// Artifact bytes are retained or expected to be retained.
    Retained,
    /// Artifact metadata exists but bytes were removed by an operator.
    ManuallyRemoved,
    /// Artifact bytes are missing.
    Missing,
}
