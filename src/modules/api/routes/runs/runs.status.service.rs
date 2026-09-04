use super::{
    describe_report, load_runs, now_iso, runtime_failure, save_run, ApiError, AppState, Arc,
    RunStatus, StoredRun, Value,
};

#[path = "infer_run_status.rs"]
/// Infers the persisted run state from manager status data.
mod status_inference;
#[path = "runs.status.manager_merge.rs"]
/// Merges manager status data into stored run fields.
mod manager_merge;
#[path = "runs.status.refresh.rs"]
/// Refreshes an active run from the manager endpoint.
mod refresh;

pub(crate) use manager_merge::merge_from_manager;
pub(crate) use refresh::refresh_running_run;
use status_inference::harness_job_id;
pub(crate) use status_inference::{agent_report_score, infer_run_status, status_from_current};
