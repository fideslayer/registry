use super::{
    create_stored_run_for_flow, empty_to_none, load_flow, normalized_system_id, now_iso,
    required_flow_system_id, save_run, ApiError, AppState, CreateRunForFlowRequest,
    CreateRunOptions, ExecuteRunRequest, ReviewRequest, Run, RunExecutionTarget, RunStatus,
    StepStatus, StoredRun, SubmitRunResultRequest, Value,
};

/// Provides archive and restore lifecycle operations.
#[path = "run_lifecycle/runs.lifecycle.archival.rs"]
mod runs_lifecycle_archival;
/// Provides manual lifecycle-run creation.
#[path = "run_lifecycle/runs.lifecycle.creation.rs"]
mod runs_lifecycle_creation;
/// Checks step evidence against Flow requirements and grades it.
#[path = "run_evidence/runs.evidence_check.rs"]
pub(crate) mod evidence_check;
/// Enforces the evidence rule a user applied from a miss review.
#[path = "run_evidence/runs.evidence_rule.rs"]
pub(crate) mod evidence_rule;
/// Checks the artifacts a plan asks for.
#[path = "run_evidence/runs.planned_artifacts.rs"]
pub(crate) mod planned_artifacts;
/// Provides local-agent execution handoff operations.
#[path = "run_lifecycle/runs.lifecycle.execution.rs"]
mod runs_lifecycle_execution;
/// Persists lifecycle mutations.
#[path = "run_lifecycle_support/runs.lifecycle.persistence.rs"]
mod runs_lifecycle_persistence;
/// Provides local-agent result submission operations.
#[path = "run_result_review/runs.lifecycle.result.rs"]
mod runs_lifecycle_result;
/// Stores files that a `local_agent` uploads as evidence for its Run.
#[path = "run_artifact_upload/runs.artifact_upload.controller.rs"]
pub(crate) mod artifact_upload_controller;
/// Provides lifecycle review operations.
#[path = "run_result_review/runs.lifecycle.review.rs"]
mod runs_lifecycle_review;
/// Provides manager stop operations.
#[path = "run_stop/runs.lifecycle.stop.rs"]
mod runs_lifecycle_stop;
/// Applies manager stop outcomes.
#[path = "run_stop/runs.lifecycle.stop_outcome.rs"]
mod runs_lifecycle_stop_outcome;

/// Stores the saved plan of each Run.
#[path = "run_plan/runs.plan_store.rs"]
pub(crate) mod runs_plan_store;
/// Validates a submitted plan and builds the saved one.
#[path = "run_plan/runs.plan_build.rs"]
pub(crate) mod runs_plan_build;
/// Refuses a pass review for a Run without a plan.
#[path = "run_plan/runs.plan_gate.rs"]
pub(crate) mod runs_plan_gate;
/// Pure changes of one plan area.
#[path = "run_plan/runs.plan_area.rs"]
pub(crate) mod runs_plan_area;
/// Applies a change of one plan area under authorization.
#[path = "run_plan/runs.plan_area_service.rs"]
pub(crate) mod runs_plan_area_service;
/// Saves the plan of a Run.
#[path = "run_plan/runs.plan_service.rs"]
mod runs_plan_service;

pub(crate) use runs_plan_service::set_run_plan;
pub(crate) use runs_lifecycle_archival::{archive_run, unarchive_run};
pub(crate) use runs_lifecycle_creation::create_manual_run_for_flow;
pub(crate) use runs_lifecycle_execution::execute_run;
pub(crate) use runs_lifecycle_result::{apply_run_result, submit_run_result};
pub(crate) use runs_lifecycle_review::review_run;
pub(crate) use runs_lifecycle_stop::stop_run;
