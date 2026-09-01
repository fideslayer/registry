use serde::{Deserialize, Serialize};

use super::super::export::WorkspaceImportResult;

/// Explicit decision supplied for a persisted Registry import plan.
#[derive(Debug, Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
pub(crate) enum WorkspaceImportDecision {
    /// Represents the `Approve` case.
    Approve,
    /// Represents the `Deny` case.
    Deny,
}

/// Request body for approving or denying a pending import plan.
#[derive(Debug, Deserialize, utoipa::ToSchema)]
pub(crate) struct WorkspaceImportDecisionRequest {
    /// Holds the `decision` value.
    pub(crate) decision: WorkspaceImportDecision,
}

/// Result of a Registry-owned import-plan decision.
#[derive(Debug, Serialize, utoipa::ToSchema)]
pub(crate) struct WorkspaceImportDecisionResult {
    /// Holds the `plan_id` value.
    pub(crate) plan_id: String,
    /// Holds the `status` value.
    pub(crate) status: String,
    /// Holds the `result` value.
    pub(crate) result: Option<WorkspaceImportResult>,
}
