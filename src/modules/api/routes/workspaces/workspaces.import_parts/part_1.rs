use std::{collections::HashSet, sync::Arc};

use super::export::{
    WorkspaceExportEnvironment, WorkspaceExportFlow, WorkspaceExportSystem, WorkspaceImport,
    WorkspaceImportResult,
};
use crate::modules::api::service::flows_route_service::flowchart::validate_mermaid_flowchart;
use crate::modules::api::service::systems_route::System;
use crate::modules::api::service::{
    load_environment_settings, now_iso, require_workspace_membership, save_environment_settings,
    save_flow,
    systems_create::required_system_name,
    systems_repository::{load_system_by_workspace_and_name, load_systems, save_system},
    ApiError, AppState, DeploymentEnvironment, EnvironmentRef, EnvironmentSettings, Flow,
};
use axum::{
    extract::{Path, State},
    http::HeaderMap,
    Json,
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
    Ok(Json(apply_workspace_import(
        &state,
        &workspace_id,
        request,
    )?))
}
