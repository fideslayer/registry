use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::modules::api::service::EnvironmentRef;

use super::RunSuiteSynthesis;

/// `RunSuite` / run set record for one human release report.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, utoipa::ToSchema)]
#[expect(clippy::derive_partial_eq_without_eq, reason = "serde_json::Value is not Eq")]
pub struct RunSuite {
    /// Stable Run Suite identifier.
    pub(crate) id: String,
    /// Product change context under review: PR, branch, release candidate, or manual note.
    #[schema(value_type = Object)]
    pub(crate) change_context: Value,
    /// Selected system-scoped Environment shared by every run in the set.
    pub(crate) environment: EnvironmentRef,
    /// Flow ids selected for this Run Suite.
    pub(crate) flow_ids: Vec<String>,
    /// Run ids created or attached to this Run Suite.
    pub(crate) run_ids: Vec<String>,
    /// Current roll-up status for the check.
    pub(crate) status: RunSuiteStatus,
    /// Suite-level report synthesis prepared from each Flow Run report.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) synthesis: Option<RunSuiteSynthesis>,
    /// Creation timestamp.
    pub(crate) created_at: String,
    /// Last update timestamp.
    pub(crate) updated_at: String,
}

/// `RunSuite` roll-up state used by the human review surface.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum RunSuiteStatus {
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
