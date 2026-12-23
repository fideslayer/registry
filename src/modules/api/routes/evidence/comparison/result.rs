use serde::{Deserialize, Serialize};

use super::{
    BaselineSelection, ComparisonEvidenceLink, ComparisonKey, ComparisonRunSummary,
    ComparisonStatus, ComparisonVerdict, MeaningfulChange, RecommendedAction,
};

/// Canonical comparison result for a current run and selected baseline.
#[derive(Debug, Clone, Serialize, Deserialize, utoipa::ToSchema)]
pub struct RunComparison {
    /// Comparison verdict for release review.
    pub(crate) verdict: ComparisonVerdict,
    /// Current run id value for this API data type.
    pub(crate) current_run_id: String,
    /// Selected baseline run id, when available.
    pub(crate) baseline_run_id: Option<String>,
    /// Comparison key used for baseline selection.
    pub(crate) comparison_key: ComparisonKey,
    /// Baseline selection metadata.
    pub(crate) baseline_selection: BaselineSelection,
    /// Baseline run summary, when available.
    pub(crate) baseline_run: Option<ComparisonRunSummary>,
    /// Current run summary.
    pub(crate) current_run: ComparisonRunSummary,
    /// Meaningful changes that may affect release confidence.
    pub(crate) meaningful_changes: Vec<MeaningfulChange>,
    /// Evidence links for current and baseline run outputs.
    pub(crate) evidence_links: Vec<ComparisonEvidenceLink>,
    /// Recommended reviewer action.
    pub(crate) recommended_action: RecommendedAction,
    /// Completeness status for this comparison.
    pub(crate) comparison_status: ComparisonStatus,
    /// Reason for partial, degraded, or inconclusive status.
    pub(crate) reason: Option<String>,
}
