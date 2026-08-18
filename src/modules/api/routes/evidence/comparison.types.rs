use serde::{Deserialize, Serialize};

use super::{EnvironmentRef, RunStatus};

#[derive(Debug, Clone, Serialize, Deserialize, utoipa::ToSchema)]
/// Canonical comparison result for a current run and selected baseline.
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

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
/// Comparison verdict states used by the product API server.
pub enum ComparisonVerdict {
    /// Current run improved over baseline.
    Improved,
    /// Current run regressed against baseline.
    Regressed,
    /// Current run is meaningfully unchanged.
    Unchanged,
    /// Comparison cannot produce a confident verdict.
    Inconclusive,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
/// Comparison completeness states used by the product API server.
pub enum ComparisonStatus {
    /// Comparison has enough evidence and compatible inputs.
    Complete,
    /// Comparison is valid but some inputs changed.
    Partial,
    /// Comparison is valid but evidence is missing.
    Degraded,
    /// Comparison cannot be made confidently.
    Inconclusive,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
/// Reviewer action recommended by the canonical comparison.
pub enum RecommendedAction {
    /// No reviewer action is needed.
    NoAction,
    /// Reviewer should investigate changed evidence.
    Investigate,
    /// Reviewer should rerun before deciding.
    Rerun,
    /// Reviewer should block release.
    BlockRelease,
    /// Reviewer should manually review comparison context.
    ManualReview,
}

#[derive(Debug, Clone, Serialize, Deserialize, utoipa::ToSchema)]
/// Stable identity fields used to select compatible baselines.
pub struct ComparisonKey {
    /// Flow id value for this API data type.
    pub(crate) flow_id: String,
    /// Flow version value for this API data type.
    pub(crate) flow_version: String,
    /// System-scoped Environment identity value for this API data type.
    pub(crate) environment: EnvironmentRef,
}

#[derive(Debug, Clone, Serialize, Deserialize, utoipa::ToSchema)]
/// Baseline selection metadata used by comparison surfaces.
pub struct BaselineSelection {
    /// Selection strategy value for this API data type.
    pub(crate) strategy: String,
    /// Selected completed timestamp, when a baseline exists.
    pub(crate) selected_completed_at: Option<String>,
    /// Reason value for this API data type.
    pub(crate) reason: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, utoipa::ToSchema)]
/// Compact run summary used by comparison surfaces.
pub struct ComparisonRunSummary {
    /// Run id value for this API data type.
    pub(crate) run_id: String,
    /// Status value for this API data type.
    pub(crate) status: RunStatus,
    /// Verdict score value for this API data type.
    pub(crate) agent_result: Option<f64>,
    /// Target System-scoped Environment for this run.
    pub(crate) environment: EnvironmentRef,
    /// Completed at value for this API data type.
    pub(crate) completed_at: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, utoipa::ToSchema)]
/// Meaningful comparison change used by release review.
pub struct MeaningfulChange {
    /// Change type value for this API data type.
    pub(crate) change_type: String,
    /// Human-readable label for this change.
    pub(crate) label: String,
    /// Baseline value summary.
    pub(crate) baseline: Option<String>,
    /// Current value summary.
    pub(crate) current: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, utoipa::ToSchema)]
/// Evidence link used by the comparison panel.
pub struct ComparisonEvidenceLink {
    /// Link label value for this API data type.
    pub(crate) label: String,
    /// Current run evidence URL.
    pub(crate) current_url: Option<String>,
    /// Baseline run evidence URL.
    pub(crate) baseline_url: Option<String>,
}
