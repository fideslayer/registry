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

pub(crate) use operations::{
    apply_workspace_import, prepare_import, validate_import_version,
};

/// Imports Registry-owned data into one authorized Workspace using fresh server-owned identifiers.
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
    Ok(Json(apply_workspace_import(&state, &workspace_id, &request)?))
}
