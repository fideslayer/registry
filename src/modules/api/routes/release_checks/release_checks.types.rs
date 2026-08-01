use serde::{Deserialize, Serialize};
use serde_json::Value;

/// Release check / run set record for one human release decision.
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
    /// All attached runs are complete and ready for human Go/No-Go review.
    Ready,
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
