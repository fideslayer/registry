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

#[cfg(test)]
pub(crate) use operations::apply_workspace_import;

pub(crate) use operations::{
    apply_workspace_import_in_transaction, import_transaction, prepare_import,
    validate_import_version,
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
    let (mut plan, fingerprint) =
        super::import_plan::build_workspace_import_plan(&state, &workspace_id, &request)?;
    plan.measure_flow_budgets().await?;
    let mut result = import_transaction(&state, |transaction| {
        super::import_plan::require_fingerprint(
            transaction,
            &workspace_id,
            &request,
            &fingerprint,
        )?;
        apply_workspace_import_in_transaction(transaction, &workspace_id, &request)
    })?;
    result.warnings = plan.warnings;
    Ok(Json(result))
}
