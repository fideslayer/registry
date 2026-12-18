use serde::{Deserialize, Serialize};

use super::miss_cause::{Improvement, MissCause};
use crate::modules::api::service::ChangeKind;

/// An earlier Run that said Go, or had no check, for the missed area.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, utoipa::ToSchema)]
pub struct AffectedRun {
    /// Run id.
    pub run_id: String,
    /// Pull request number, when the Run has one.
    pub pr_number: Option<i64>,
    /// Head commit of the Run.
    pub head_sha: Option<String>,
    /// Verdict the Run gave.
    pub verdict: String,
    /// How this Run missed the gap.
    pub cause: MissCause,
}

/// Request body of `create_miss_review`: a gap found after a Go.
#[derive(Debug, Clone, Serialize, Deserialize, utoipa::ToSchema)]
pub struct CreateMissReviewRequest {
    /// Kind of the area that had the gap.
    pub area_kind: ChangeKind,
    /// What was missed, in plain words.
    pub description: String,
    /// Pull request where the gap was found, if any.
    pub pr_number: Option<i64>,
    /// Commit where the gap was found, if any.
    pub head_sha: Option<String>,
}

/// The miss report: what was missed, since when, which Runs said Go, and why.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, utoipa::ToSchema)]
pub struct MissReport {
    /// Report id.
    pub id: String,
    /// System that owns the report.
    pub system_id: String,
    /// Kind of the missed area.
    pub area_kind: ChangeKind,
    /// What was missed.
    pub description: String,
    /// Pull request where the gap was found, if any.
    pub pr_number: Option<i64>,
    /// Commit where the gap was found, if any.
    pub head_sha: Option<String>,
    /// When the report was created.
    pub created_at: String,
    /// Time of the oldest affected Run; null when none.
    pub since: Option<String>,
    /// Main cause: the cause of the newest affected Run.
    pub cause: MissCause,
    /// Earlier Runs that said Go for the area or had no check.
    pub affected_runs: Vec<AffectedRun>,
    /// Improvements the user can apply, one `apply` call each.
    pub actions: Vec<Improvement>,
}
