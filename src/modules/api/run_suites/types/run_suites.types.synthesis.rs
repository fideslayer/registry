use serde::{Deserialize, Serialize};

use super::FlowReport;

/// Agent-prepared full report synthesis over all Flow Run reports in the suite.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
pub struct RunSuiteSynthesis {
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
    /// Result of each selected Flow that has an attached Run, in suite order.
    #[serde(default)]
    pub(crate) flows: Vec<FlowReport>,
    /// Ids of the failed Flows in `flows` order, for a "next failing flow" link.
    #[serde(default)]
    pub(crate) failed_flow_ids: Vec<String>,
}

/// One Flow-owned evidence requirement projected into the suite report.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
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
#[derive(Debug, Copy, Clone, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum EvidenceRequirementStatus {
    /// The requirement has at least one cited evidence reference in the run report.
    Satisfied,
    /// The flow is selected but no run report evidence currently satisfies the requirement.
    Missing,
}
