use super::{ArtifactRequirementLevel, EvidenceArtifactStatus, EvidenceArtifactSummary, Value};

/// Artifact snapshot extraction for evidence reports.
#[path = "evidence.report.snapshot.rs"]
mod snapshot;
/// Individual artifact-summary projection for evidence reports.
#[path = "evidence.report.item.rs"]
mod item;
/// Standard artifact-summary projection for evidence reports.
#[path = "evidence.report.summary.rs"]
mod summary;

pub(crate) use snapshot::extract_artifacts;
pub(crate) use summary::artifact_summary;
use item::artifact_summary_item;
