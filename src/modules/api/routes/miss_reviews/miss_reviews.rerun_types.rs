use serde::{Deserialize, Serialize};

/// One Run the rerun started.
#[derive(Debug, Serialize, Deserialize, utoipa::ToSchema)]
pub(crate) struct StartedRun {
    /// New Run id.
    pub(crate) run_id: String,
    /// Pull request the Run checks.
    pub(crate) pr_number: i64,
}

/// Runs started by a rerun.
#[derive(Debug, Serialize, Deserialize, utoipa::ToSchema)]
pub(crate) struct RerunResponse {
    /// One entry per affected pull request head.
    pub(crate) started: Vec<StartedRun>,
}
