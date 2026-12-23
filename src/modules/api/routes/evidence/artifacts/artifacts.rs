use super::{
    ArtifactPurpose, ArtifactReference, ArtifactRequirementLevel, ArtifactRetentionStatus,
    EvidenceArtifactStatus, EvidenceArtifactSummary, StoredRun, Value,
};

#[path = "references.rs"]
/// Builds durable artifact references from stored run evidence.
mod artifact_references;
#[path = "virtual.rs"]
/// Builds references for virtual and conditionally missing evidence artifacts.
mod artifact_virtual;
#[path = "classification.rs"]
/// Classifies artifact evidence requirements and review purpose.
mod artifact_classification;
#[path = "status.rs"]
/// Evaluates evidence artifact readiness for a run.
mod artifact_status;

/// Builds durable object-store references for run evidence artifacts.
pub(crate) use artifact_references::artifact_manifest;
pub(crate) use artifact_classification::{purpose_for, requirement_for};
/// Derives the top-level artifact persistence status.
pub(crate) use artifact_status::artifact_status;
