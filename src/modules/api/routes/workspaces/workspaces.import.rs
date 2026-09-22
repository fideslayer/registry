use std::sync::Arc;

use super::export::{WorkspaceImport, WorkspaceImportResult};
use crate::modules::api::service::{require_workspace_membership, ApiError, AppState};
use axum::{
    extract::{Path, State},
    http::HeaderMap,
    Json,
};

#[path = "workspaces.import.operations.rs"]
/// Provides named workspace import operations.
mod operations;

/// Validates every imported Flow before any resources or plans are persisted.
pub(crate) async fn validate_flow_budgets(request: &WorkspaceImport) -> Result<(), ApiError> {
    for system in &request.systems {
        for flow in &system.flows {
            crate::modules::api::service::flows_route_service::instructions_budget::validate_instructions(&flow.instructions).await?;
        }
    }
    Ok(())
}

pub(crate) use operations::{
    apply_workspace_import, apply_workspace_import_in_transaction, import_transaction, prepare_import, validate_import_version,
};

/// Reconciles Registry-owned data in an authorized Workspace while preserving existing identities.
#[utoipa::path(
    post,
    path = "/api/v1/workspaces/{workspace_id}/import",
    params(("workspace_id" = String, Path, description = "Destination workspace identifier")),
    request_body = WorkspaceImport,
    responses((status = 200, description = "Imported Registry-owned workspace data", body = WorkspaceImportResult))
)]
pub(crate) async fn import_workspace(
    State(state): State<Arc<AppState>>,
    Path(workspace_id): Path<String>,
    headers: HeaderMap,
    Json(request): Json<WorkspaceImport>,
) -> Result<Json<WorkspaceImportResult>, ApiError> {
    require_workspace_membership(&state, &headers, &workspace_id).await?;
    validate_flow_budgets(&request).await?;
    Ok(Json(apply_workspace_import(&state, &workspace_id, &request)?))
}
