use serde::{Deserialize, Serialize};

use super::evidence_types_artifact_status::EvidenceArtifactStatus;
use crate::modules::api::service::evidence_artifact_contracts::{
    ArtifactPurpose, ArtifactRequirementLevel, ArtifactRetentionStatus,
};

#[derive(Debug, Clone, Serialize, Deserialize, utoipa::ToSchema)]
/// Durable artifact metadata exposed in Evidence.
pub struct ArtifactReference {
    /// Product artifact identifier.
    pub(crate) artifact_id: String,
    /// Artifact kind.
    pub(crate) kind: String,
    /// Human-readable artifact label.
    pub(crate) label: String,
    /// Requirement level for reviewability.
    pub(crate) requirement: ArtifactRequirementLevel,
    /// Product purpose.
    pub(crate) purpose: ArtifactPurpose,
    /// Upload/access status.
    pub(crate) status: EvidenceArtifactStatus,
    /// Stable object key, when bytes exist in durable storage.
    pub(crate) object_key: Option<String>,
    /// Content type, when known.
    pub(crate) content_type: Option<String>,
    /// Product-owned artifact URL.
    pub(crate) url: Option<String>,
    /// Retention state.
    pub(crate) retention_status: ArtifactRetentionStatus,
    /// Missing or removed reason.
    pub(crate) reason: Option<String>,
    /// Report fields or findings that cite this artifact.
    pub(crate) cited_by: Vec<String>,
    /// Flow of the Run that holds the artifact.
    pub(crate) flow_id: String,
    /// Keys of the steps whose evidence cites the artifact url.
    pub(crate) step_keys: Vec<String>,
}
