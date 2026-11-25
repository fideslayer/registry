use serde::{Deserialize, Serialize};

use super::{
    blocker::WorkspaceImportPlanBlocker,
    environment::WorkspaceImportPlanEnvironment,
    resources::{WorkspaceImportPlanFlow, WorkspaceImportPlanSystem},
    summary::WorkspaceImportPlanSummary,
    warning::WorkspaceImportPlanWarning,
};

/// Registry-owned preview awaiting an explicit decision.
#[derive(Clone, Debug, Deserialize, Serialize, utoipa::ToSchema)]
pub(crate) struct WorkspaceImportPlan {
    /// Holds the `plan_id` value.
    pub(in super::super) plan_id: String,
    /// Holds the `workspace_id` value.
    pub(in super::super) workspace_id: String,
    /// Holds the `status` value.
    pub(in super::super) status: String,
    /// Holds the `valid` value.
    pub(crate) valid: bool,
    /// Holds the `summary` value.
    pub(in super::super) summary: WorkspaceImportPlanSummary,
    /// Holds the `systems` value.
    pub(in super::super) systems: Vec<WorkspaceImportPlanSystem>,
    /// Holds the `flows` value.
    pub(in super::super) flows: Vec<WorkspaceImportPlanFlow>,
    /// Holds the `environments` value.
    pub(in super::super) environments: Vec<WorkspaceImportPlanEnvironment>,
    /// Holds the `blockers` value.
    pub(in super::super) blockers: Vec<WorkspaceImportPlanBlocker>,
    /// Non-blocking notices, such as over-budget Flows; empty when none.
    pub(in super::super) warnings: Vec<WorkspaceImportPlanWarning>,
}
