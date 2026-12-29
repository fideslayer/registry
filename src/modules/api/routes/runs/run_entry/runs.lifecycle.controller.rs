use axum::body::Bytes;
use axum::http::HeaderMap;

use super::{
    ApiError, AppState, Arc, AxumPath, CreateRunForFlowRequest, ExecuteRunRequest, Json,
    DraftAreaFlowRequest, PlanArea, PlanAreaNotApplicableRequest, ReviewRequest, Run, RunPlan, SetRunPlanRequest, State, StopRequest, SubmitRunResultRequest,
};

#[path = "../run_lifecycle/runs.lifecycle.creation.controller.rs"]
/// Decodes and dispatches manual Run creation requests.
mod creation_controller;
#[path = "../run_lifecycle/runs.lifecycle.execution.controller.rs"]
/// Records requested Run execution handoffs.
mod execution_controller;
#[path = "../run_stop/runs.lifecycle.stop.controller.rs"]
/// Stops active Run records.
mod stop_controller;
#[path = "../run_result_review/runs.lifecycle.review.controller.rs"]
/// Records Run review decisions.
mod review_controller;
#[path = "../run_lifecycle/runs.lifecycle.archival.controller.rs"]
/// Archives and restores Run records.
mod archival_controller;
#[path = "../run_plan/runs.plan_area.controller.rs"]
/// Drafts, accepts and waives the Flow of one plan area.
mod plan_area_controller;
#[path = "../run_plan_entry/runs.plan.controller.rs"]
/// Saves the plan of a Run.
mod plan_controller;
#[path = "../run_result_review/runs.lifecycle.result.controller.rs"]
/// Records one-time local-agent Run results.
mod result_controller;

pub(crate) use archival_controller::*;
pub(crate) use creation_controller::*;
pub(crate) use execution_controller::*;
pub(crate) use plan_area_controller::*;
pub(crate) use plan_controller::*;
pub(crate) use result_controller::*;
pub(crate) use review_controller::*;
pub(crate) use stop_controller::*;
