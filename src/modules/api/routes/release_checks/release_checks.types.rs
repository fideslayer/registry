use serde::{Deserialize, Serialize};
use serde_json::Value;

/// Release check / run set record for one human release report.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[expect(
    clippy::derive_partial_eq_without_eq,
    reason = "serde_json::Value is not Eq"
)]
pub struct ReleaseCheck {
    /// Stable release-check identifier.
    pub(crate) id: String,
    /// Product change context under review: PR, branch, release candidate, or manual note.
    pub(crate) change_context: Value,
    /// Selected system environment shared by every run in the set.
    pub(crate) environment_key: String,
    /// Flow ids selected for this release check.
    pub(crate) flow_ids: Vec<String>,
    /// Run ids created or attached to this release check.
    pub(crate) run_ids: Vec<String>,
    /// Current roll-up status for the check.
    pub(crate) status: ReleaseCheckStatus,
    /// Suite-level report synthesis prepared from each Flow Run report.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) synthesis: Option<ReleaseCheckSynthesis>,
    /// Creation timestamp.
    pub(crate) created_at: String,
    /// Last update timestamp.
    pub(crate) updated_at: String,
}

/// Release-check roll-up state used by the human review surface.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ReleaseCheckStatus {
    /// Check is configured but no runs are attached yet.
    Pending,
    /// At least one run is still active.
    Running,
    /// At least one run surfaced a release blocker.
    Blocked,
    /// At least one run failed before a reviewable report could be produced.
    Failed,
    /// All attached runs are complete and ready for human review.
    Ready,
}

/// Agent-prepared full report synthesis over all Flow Run reports in the suite.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReleaseCheckSynthesis {
    /// Human-readable summary for the full release report.
    pub(crate) summary: String,
    /// Number of Flow Run reports included in the synthesis.
    pub(crate) run_report_count: usize,
    /// Number of selected flows expected in the run set.
    pub(crate) flow_count: usize,
    /// Conclusions extracted across the individual Flow Run reports.
    pub(crate) conclusions: Vec<String>,
    /// Blocking findings that need product/engineering ownership.
    pub(crate) blockers: Vec<String>,
    /// Missing evidence or gaps across the suite.
    pub(crate) gaps: Vec<String>,
    /// Questions left for the human reviewer.
    pub(crate) open_questions: Vec<String>,
    /// Matrix of Flow-owned evidence requirements and whether attached Run reports satisfy them.
    #[serde(default)]
    pub(crate) evidence_matrix: Vec<EvidenceRequirementRow>,
}

/// One Flow-owned evidence requirement projected into the suite report.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EvidenceRequirementRow {
    /// Flow that owns this required evidence.
    pub(crate) flow_id: String,
    /// Run report that was checked for this evidence, when a run exists.
    pub(crate) run_id: Option<String>,
    /// Required evidence text from the Flow report template.
    pub(crate) requirement: String,
    /// Whether the attached Run report cites evidence for this requirement.
    pub(crate) status: EvidenceRequirementStatus,
    /// Evidence refs found in the Run report answers.
    pub(crate) evidence_refs: Vec<String>,
}

/// Requirement coverage status in the release report evidence matrix.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EvidenceRequirementStatus {
    /// The requirement has at least one cited evidence reference in the run report.
    Satisfied,
    /// The flow is selected but no run report evidence currently satisfies the requirement.
    Missing,
}

/// Request body for creating a release check/run set.
#[derive(Debug, Deserialize)]
pub(crate) struct CreateReleaseCheckRequest {
    /// Product change context under review.
    pub(crate) change_context: Value,
    /// Selected system environment key.
    pub(crate) environment_key: String,
    /// Flow ids to run/review as one release check.
    pub(crate) flow_ids: Vec<String>,
    /// Optional run ids already started for this release check.
    #[serde(default)]
    pub(crate) run_ids: Vec<String>,
}

/// Request body for the unified manual run trigger endpoint.
#[derive(Debug, Deserialize)]
pub(crate) struct StartReleaseCheckRunsRequest {
    /// Product change context under review.
    #[serde(default)]
    pub(crate) change_context: Value,
    /// Selected system environment key shared by every Flow Run.
    pub(crate) environment_key: String,
    /// Flow ids to trigger as one release check/run set.
    pub(crate) flow_ids: Vec<String>,
}

/// Request body for the canonical Validation start endpoint.
pub(crate) type StartValidationRunsRequest = StartReleaseCheckRunsRequest;

/// Response body returned after triggering a grouped manual run.
#[derive(Debug, Serialize)]
pub(crate) struct StartValidationRunsResponse {
    /// Canonical parent Validation record.
    pub(crate) validation: ReleaseCheck,
    /// Transitional compatibility alias for older Release Check clients.
    pub(crate) release_check: ReleaseCheck,
    /// Flow Run records created by this trigger.
    pub(crate) runs: Vec<super::Run>,
    /// Flow definitions selected for this grouped run.
    pub(crate) flows: Vec<super::Flow>,
}
