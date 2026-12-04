use std::sync::Arc;

use super::import_plan::{load_plan, transition_plan};
use crate::modules::api::service::{require_workspace_membership, ApiError, AppState};
use axum::{
    extract::{Path, State},
    http::HeaderMap,
    Json,
};

#[path = "workspaces.import.decision.approval.rs"]
/// Applies approved workspace-import plans.
mod approval;
#[path = "workspaces.import.decision.contracts.rs"]
/// Defines request and response contracts for import-plan decisions.
mod contracts;

use approval::approve_plan;
use contracts::{
    WorkspaceImportDecision, WorkspaceImportDecisionRequest, WorkspaceImportDecisionResult,
};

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
            let (mut plan, fingerprint) = super::import_plan::build_workspace_import_plan(
                &state,
                &workspace_id,
                &stored.document,
            )?;
            if fingerprint != stored.fingerprint {
                return Err(ApiError::Conflict(
                    "import plan is stale; create a new plan before approving".to_string(),
                ));
            }
            plan.measure_flow_budgets().await?;
            let warnings = plan.warnings;
            approve_plan(&state, &workspace_id, &plan_id, &stored).map(|mut decision| {
                if let Some(result) = decision.result.as_mut() {
                    result.warnings = warnings;
                }
                Json(decision)
            })
        }
    }
}
