use std::sync::Arc;

use axum::{
    extract::{Path, State},
    http::HeaderMap,
    Json,
};
use serde::{Deserialize, Serialize};

use super::export::WorkspaceImportResult;
use super::import::apply_workspace_import;
use super::import_plan::{build_workspace_import_plan, load_plan, transition_plan};
use crate::modules::api::service::{require_workspace_membership, ApiError, AppState};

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
    decision: WorkspaceImportDecision,
}

/// Result of a Registry-owned import-plan decision.
#[derive(Debug, Serialize, utoipa::ToSchema)]
pub(crate) struct WorkspaceImportDecisionResult {
    /// Holds the `plan_id` value.
    plan_id: String,
    /// Holds the `status` value.
    status: String,
    /// Holds the `result` value.
    result: Option<WorkspaceImportResult>,
}

/// Approves or denies a persisted plan; Registry alone applies approved documents.
#[utoipa::path(
    post,
    path = "/api/v1/workspaces/{workspace_id}/import/plans/{plan_id}/decision",
    params(
        ("workspace_id" = String, Path, description = "Destination workspace identifier"),
        ("plan_id" = String, Path, description = "Persisted import plan identifier")
    ),
    request_body = WorkspaceImportDecisionRequest,
    responses((status = 200, description = "Registry import-plan decision", body = WorkspaceImportDecisionResult))
)]
pub(crate) async fn decide_workspace_import(
    State(state): State<Arc<AppState>>,
    Path((workspace_id, plan_id)): Path<(String, String)>,
    headers: HeaderMap,
    Json(request): Json<WorkspaceImportDecisionRequest>,
) -> Result<Json<WorkspaceImportDecisionResult>, ApiError> {
    require_workspace_membership(&state, &headers, &workspace_id).await?;
    let stored = load_plan(&state, &plan_id, &workspace_id)?;
    if stored.status != "pending" {
        return Err(ApiError::Conflict(format!(
            "import plan is already {}",
            stored.status
        )));
    }

    match request.decision {
        WorkspaceImportDecision::Deny => {
            transition_plan(&state, &plan_id, &workspace_id, "pending", "denied")?;
            Ok(Json(WorkspaceImportDecisionResult {
                plan_id,
                status: "denied".to_string(),
                result: None,
            }))
        }
        WorkspaceImportDecision::Approve => {
            approve_plan(&state, &workspace_id, &plan_id, &stored).map(Json)
        }
    }
}

/// Performs the `approve_plan` internal operation.
fn approve_plan(
    state: &AppState,
    workspace_id: &str,
    plan_id: &str,
    stored: &super::import_plan::StoredWorkspaceImportPlan,
) -> Result<WorkspaceImportDecisionResult, ApiError> {
    let (current, fingerprint) =
        build_workspace_import_plan(state, workspace_id, &stored.document)?;
    if !current.valid {
        return Err(ApiError::Conflict(
            "import plan is blocked by current Registry state".to_string(),
        ));
    }
    if fingerprint != stored.fingerprint {
        return Err(ApiError::Conflict(
            "import plan is stale; create a new plan before approving".to_string(),
        ));
    }

    transition_plan(state, plan_id, workspace_id, "pending", "applying")?;
    let result = match apply_workspace_import(state, workspace_id, &stored.document) {
        Ok(result) => result,
        Err(error) => {
            drop(transition_plan(
                state,
                plan_id,
                workspace_id,
                "applying",
                "pending",
            ));
            return Err(error);
        }
    };
    transition_plan(state, plan_id, workspace_id, "applying", "applied")?;
    Ok(WorkspaceImportDecisionResult {
        plan_id: plan_id.to_string(),
        status: "applied".to_string(),
        result: Some(result),
    })
}
