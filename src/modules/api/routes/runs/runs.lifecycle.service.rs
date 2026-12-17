use super::{
    create_stored_run_for_flow, empty_to_none, load_flow, normalized_system_id, now_iso,
    required_flow_system_id, save_run, ApiError, AppState, CreateRunForFlowRequest,
    CreateRunOptions, ExecuteRunRequest, ReviewRequest, Run, RunExecutionTarget, RunStatus,
    StepStatus, StoredRun, SubmitRunResultRequest, Value,
};

/// Provides archive and restore lifecycle operations.
#[path = "runs.lifecycle.archival.rs"]
mod runs_lifecycle_archival;
/// Provides manual lifecycle-run creation.
#[path = "runs.lifecycle.creation.rs"]
mod runs_lifecycle_creation;
/// Checks step evidence against Flow requirements and grades it.
#[path = "runs.evidence_check.rs"]
pub(crate) mod evidence_check;
/// Enforces the evidence rule a user applied from a miss review.
#[path = "runs.evidence_rule.rs"]
pub(crate) mod evidence_rule;
/// Provides local-agent execution handoff operations.
#[path = "runs.lifecycle.execution.rs"]
mod runs_lifecycle_execution;
/// Persists lifecycle mutations.
#[path = "runs.lifecycle.persistence.rs"]
mod runs_lifecycle_persistence;
/// Provides local-agent result submission operations.
#[path = "runs.lifecycle.result.rs"]
mod runs_lifecycle_result;
/// Provides lifecycle review operations.
#[path = "runs.lifecycle.review.rs"]
mod runs_lifecycle_review;
/// Provides manager stop operations.
#[path = "runs.lifecycle.stop.rs"]
mod runs_lifecycle_stop;
/// Applies manager stop outcomes.
#[path = "runs.lifecycle.stop_outcome.rs"]
mod runs_lifecycle_stop_outcome;

/// Stores the saved plan of each Run.
#[path = "runs.plan_store.rs"]
pub(crate) mod runs_plan_store;
/// Validates a submitted plan and builds the saved one.
#[path = "runs.plan_build.rs"]
pub(crate) mod runs_plan_build;
/// Refuses a pass review for a Run without a plan.
#[path = "runs.plan_gate.rs"]
pub(crate) mod runs_plan_gate;
/// Pure changes of one plan area.
#[path = "runs.plan_area.rs"]
pub(crate) mod runs_plan_area;
/// Applies a change of one plan area under authorization.
#[path = "runs.plan_area_service.rs"]
pub(crate) mod runs_plan_area_service;
/// Saves the plan of a Run.
#[path = "runs.plan_service.rs"]
mod runs_plan_service;

pub(crate) use runs_plan_service::set_run_plan;
pub(crate) use runs_lifecycle_archival::{archive_run, unarchive_run};
pub(crate) use runs_lifecycle_creation::create_manual_run_for_flow;
pub(crate) use runs_lifecycle_execution::execute_run;
pub(crate) use runs_lifecycle_result::{apply_run_result, submit_run_result};
pub(crate) use runs_lifecycle_review::review_run;
pub(crate) use runs_lifecycle_stop::stop_run;
