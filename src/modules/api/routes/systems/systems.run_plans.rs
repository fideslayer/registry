//! Test plans that an agent writes before any Run exists. Approving a plan creates one Run per planned Flow.

use serde::{Deserialize, Serialize};

use crate::modules::api::service::RunGithubContext;

#[path = "systems.run_plans.controller.rs"]
/// HTTP handlers for System test plans.
mod controller;
#[path = "systems.run_plans.service.rs"]
/// Creates, reads, approves and gates System test plans.
pub(crate) mod service;

pub(crate) use controller::{
    __path_approve_run_plan, __path_create_run_plan, __path_get_run_plan, __path_list_run_plans,
    approve_run_plan, create_run_plan, get_run_plan, list_run_plans,
};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize, Serialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
/// Whether a test plan waits for approval or has created its Runs.
pub(crate) enum RunPlanStatus {
    /// The plan waits for approval. No Run exists for it yet.
    #[default]
    Planning,
    /// The plan is approved and `run_ids` lists the Runs it created.
    Approved,
}

impl RunPlanStatus {
    /// Returns the stored text value of a plan status.
    pub(crate) const fn as_str(self) -> &'static str {
        match self {
            Self::Planning => "planning",
            Self::Approved => "approved",
        }
    }
}

#[derive(Clone, Debug, Deserialize, Serialize, utoipa::ToSchema)]
/// One step that the agent will test in a planned Flow.
pub(crate) struct PlanStep {
    /// Stable identifier of the step inside its Flow.
    pub(crate) key: String,
    /// Human-readable name of the step.
    pub(crate) name: String,
}

#[derive(Clone, Debug, Deserialize, Serialize, utoipa::ToSchema)]
/// One Flow in a test plan with the steps the agent will test.
pub(crate) struct PlannedFlow {
    /// Identifier of a Flow of the plan's System.
    pub(crate) flow_id: String,
    /// Steps in test order. At least one.
    pub(crate) steps: Vec<PlanStep>,
}

#[derive(Clone, Debug, Deserialize, Serialize, utoipa::ToSchema)]
/// A test plan for one pull request commit, stored before any Run exists.
pub(crate) struct RunPlan {
    /// Plan identifier.
    pub(crate) id: String,
    /// System that owns the plan.
    pub(crate) system_id: String,
    /// GitHub pull request context that the approved Runs record.
    pub(crate) github: RunGithubContext,
    /// Flows and their steps, in plan order.
    pub(crate) flows: Vec<PlannedFlow>,
    /// Principal that wrote the plan.
    pub(crate) author: String,
    /// Creation time, RFC 3339.
    pub(crate) created_at: String,
    /// `planning` until approval; `approved` once its Runs exist.
    pub(crate) status: RunPlanStatus,
    /// Runs that approval created, one per planned Flow. Empty while planning.
    pub(crate) run_ids: Vec<String>,
}

#[derive(Debug, Deserialize, utoipa::ToSchema)]
/// Request body that writes a test plan for one pull request commit.
pub(crate) struct CreateRunPlanRequest {
    /// Pull request and commit that the approved Runs will record.
    pub(crate) github: RunGithubContext,
    /// Flows to test, with their steps.
    pub(crate) flows: Vec<PlannedFlow>,
}

#[derive(Debug, Deserialize, utoipa::IntoParams)]
#[into_params(parameter_in = Query)]
/// Query string that names the repository identity and commit of the plans to list.
pub(crate) struct RunPlanCommitQuery {
    /// GitHub numeric repository identifier.
    pub(crate) repository_id: String,
    /// Pull request head commit: 40 lowercase hexadecimal characters.
    pub(crate) sha: String,
}
