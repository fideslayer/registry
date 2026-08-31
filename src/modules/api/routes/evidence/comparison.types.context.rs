use serde::{Deserialize, Serialize};

use crate::modules::api::service::{EnvironmentRef, RunStatus};

/// Stable identity fields used to select compatible baselines.
#[derive(Debug, Clone, Serialize, Deserialize, utoipa::ToSchema)]
pub struct ComparisonKey {
    /// Flow id value for this API data type.
    pub(crate) flow_id: String,
    /// Flow version value for this API data type.
    pub(crate) flow_version: String,
    /// System-scoped Environment identity value for this API data type.
    pub(crate) environment: EnvironmentRef,
}

/// Baseline selection metadata used by comparison surfaces.
#[derive(Debug, Clone, Serialize, Deserialize, utoipa::ToSchema)]
pub struct BaselineSelection {
    /// Selection strategy value for this API data type.
    pub(crate) strategy: String,
    /// Selected completed timestamp, when a baseline exists.
    pub(crate) selected_completed_at: Option<String>,
    /// Reason value for this API data type.
    pub(crate) reason: Option<String>,
}

/// Compact run summary used by comparison surfaces.
#[derive(Debug, Clone, Serialize, Deserialize, utoipa::ToSchema)]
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
