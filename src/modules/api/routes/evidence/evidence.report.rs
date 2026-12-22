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
#[cfg(test)]
pub(crate) use summary::artifact_summary;
pub(crate) use item::flow_uses_browser;
pub(crate) use summary::artifact_summary_for_flow;
use item::artifact_summary_item;
