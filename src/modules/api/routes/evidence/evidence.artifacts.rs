use super::{
    ArtifactPurpose, ArtifactReference, ArtifactRequirementLevel, ArtifactRetentionStatus,
    EvidenceArtifactStatus, EvidenceArtifactSummary, StoredRun, Value,
};

#[path = "evidence.artifact_references.rs"]
/// Builds durable artifact references from stored run evidence.
mod artifact_references;
#[path = "evidence.artifact_status.rs"]
/// Evaluates evidence artifact readiness for a run.
mod artifact_status;

/// Builds durable object-store references for run evidence artifacts.
pub(crate) use artifact_references::artifact_manifest;
/// Derives the top-level artifact persistence status.
pub(crate) use artifact_status::artifact_status;
