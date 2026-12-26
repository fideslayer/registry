use serde::{Deserialize, Serialize};

use super::ChangeKind;
use crate::modules::api::service::PlannedArtifact;

/// One area in a plan the agent submits.
#[derive(Debug, Clone, Serialize, Deserialize, utoipa::ToSchema)]
pub struct PlanAreaInput {
    /// Kind of change.
    pub kind: ChangeKind,
    /// Short human title.
    pub title: String,
    /// Every changed file in the area.
    pub files: Vec<String>,
    /// Covering Flow; omit when no Flow covers the area.
    pub flow_id: Option<String>,
    /// Files the test must produce and upload. A covered `look_ui` or `email` area needs a
    /// screenshot or a video; for a UI flow plan a video of the whole flow.
    #[serde(default)]
    pub artifacts: Vec<PlannedArtifact>,
}

/// Request body of `set_run_plan`: replaces the plan of a Run that has no result yet.
#[derive(Debug, Clone, Serialize, Deserialize, utoipa::ToSchema)]
pub struct SetRunPlanRequest {
    /// Changed areas. Every changed file of the pull request must appear in one area.
    pub areas: Vec<PlanAreaInput>,
}

/// Request body of `record_plan_area_not_applicable`.
#[derive(Debug, Clone, Serialize, Deserialize, utoipa::ToSchema)]
pub struct PlanAreaNotApplicableRequest {
    /// Why no check applies to the area.
    pub reason: String,
}

/// Request body of `draft_plan_area_flow`: the agent drafts a Flow for an uncovered area.
#[derive(Debug, Clone, Serialize, Deserialize, utoipa::ToSchema)]
pub struct DraftAreaFlowRequest {
    /// Name of the new Flow.
    pub name: String,
    /// Instructions of the new Flow.
    pub instructions: String,
}
