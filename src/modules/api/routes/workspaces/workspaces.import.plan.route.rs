use std::sync::Arc;

use axum::{
    extract::{Path, State},
    http::HeaderMap,
    Json,
};

use super::{
    builder::build_workspace_import_plan,
    contracts::WorkspaceImportPlan,
    super::export::WorkspaceImport,
    persistence::persist_plan,
};
use crate::modules::api::service::{require_workspace_membership, ApiError, AppState};

/// Plans and persists a Registry-owned workspace import without applying resources.
#[utoipa::path(
    post,
    path = "/api/v1/workspaces/{workspace_id}/import/plan",
    params(("workspace_id" = String, Path, description = "Destination workspace identifier")),
    request_body = WorkspaceImport,
    responses((status = 200, description = "Persisted Registry-owned workspace import plan", body = WorkspaceImportPlan))
)]
pub(crate) async fn plan_workspace_import(
    State(state): State<Arc<AppState>>,
    Path(workspace_id): Path<String>,
    headers: HeaderMap,
    Json(request): Json<WorkspaceImport>,
) -> Result<Json<WorkspaceImportPlan>, ApiError> {
    require_workspace_membership(&state, &headers, &workspace_id).await?;
    let (mut plan, fingerprint) = build_workspace_import_plan(&state, &workspace_id, &request)?;
    plan.validate_flow_budgets().await?;
    let plan_id = uuid::Uuid::new_v4().to_string();
    plan.plan_id.clone_from(&plan_id);
    super::super::import::import_transaction(&state, |transaction| {
        super::require_fingerprint(transaction, &workspace_id, &request, &fingerprint)?;
        persist_plan(transaction, &plan_id, &workspace_id, &request, &fingerprint)
    })?;
    Ok(Json(plan))
}
