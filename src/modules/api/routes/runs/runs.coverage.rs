use serde::{Deserialize, Serialize};

use super::ChangeKind;

/// Whether a changed area has a passing check.
#[derive(Debug, Copy, Clone, Serialize, Deserialize, PartialEq, Eq, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum CoverageStatus {
    /// A Flow ran for the commit, passed, and has evidence.
    Checked,
    /// No Flow, or no passing Run, covers the area.
    NotChecked,
    /// The covering Run failed or was rejected.
    Failed,
    /// A recorded decision says no check applies.
    NotApplicable,
}

/// One row of the coverage table: what changed, what checked it, status.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, utoipa::ToSchema)]
pub struct CoverageItem {
    /// Plan area id.
    pub area_id: String,
    /// Kind of change.
    pub kind: ChangeKind,
    /// Area title.
    pub title: String,
    /// Changed files of the area.
    pub files: Vec<String>,
    /// Covering Flow id; null when none.
    pub flow_id: Option<String>,
    /// Text of the check: the covering Flow name; null when none.
    pub checker: Option<String>,
    /// Checked, not checked, failed or not applicable.
    pub status: CoverageStatus,
    /// Newest Run of the covering Flow at the commit.
    pub run_id: Option<String>,
    /// Evidence references of that Run's steps.
    pub evidence_refs: Vec<String>,
    /// `strong`, `standard`, `weaker` or `none` (a passed step with no evidence); null without a Run.
    pub evidence_strength: Option<String>,
}
