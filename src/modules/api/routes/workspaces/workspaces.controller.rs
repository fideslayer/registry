use std::sync::Arc;

use axum::{
    extract::{Path, State},
    http::HeaderMap,
    Json,
};
use serde_json::Value;

use crate::modules::api::service::{
    workspaces_proxy::{membership_path, proxy_workspace_request, workspace_path},
    ApiError, AppState,
};

#[path = "workspaces.export.rs"]
/// Provides internal `export` behavior.
mod export;
#[path = "workspaces.import.rs"]
/// Provides internal `import` behavior.
mod import;
#[path = "workspaces.import.decision.rs"]
/// Provides internal `import_decision` behavior.
mod import_decision;
#[path = "workspaces.import.plan.rs"]
/// Provides internal `import_plan` behavior.
mod import_plan;
pub(crate) use export::{__path_export_workspace, export_workspace};
#[cfg(test)]
pub(crate) use export::{
    WorkspaceExportEnvironment, WorkspaceExportFlow, WorkspaceExportSystem, WorkspaceImport,
};
pub(crate) use import::{__path_import_workspace, import_workspace};
pub(crate) use import_decision::{__path_decide_workspace_import, decide_workspace_import};
pub(crate) use import_plan::{__path_plan_workspace_import, plan_workspace_import};

/// Lists workspaces the authenticated caller may access through Auth Service.
#[utoipa::path(
    get,
    path = "/api/v1/workspaces",
    responses((status = 200, description = "Visible workspaces", body = [Object]))
)]
pub(crate) async fn list_workspaces(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
) -> Result<Json<Value>, ApiError> {
    proxy_workspace_request(
        &state,
        &headers,
        reqwest::Method::GET,
        "/v1/workspaces",
        None,
    )
    .await
}

/// Reads a single Workspace the authenticated caller may access through Auth Service.
#[utoipa::path(
    get,
    path = "/api/v1/workspaces/{workspace_id}",
    params(("workspace_id" = String, Path, description = "Workspace identifier")),
    responses((status = 200, description = "Workspace", body = Object))
)]
pub(crate) async fn get_workspace(
    State(state): State<Arc<AppState>>,
    Path(workspace_id): Path<String>,
    headers: HeaderMap,
) -> Result<Json<Value>, ApiError> {
    proxy_workspace_request(
        &state,
        &headers,
        reqwest::Method::GET,
        &workspace_path(&workspace_id),
        None,
    )
    .await
}

/// Lists persisted memberships for a Workspace after Auth Service confirms owner access.
#[utoipa::path(
    get,
    path = "/api/v1/workspaces/{workspace_id}/memberships",
    params(("workspace_id" = String, Path, description = "Workspace identifier")),
    responses((status = 200, description = "Workspace memberships", body = [Object]))
)]
pub(crate) async fn list_workspace_memberships(
    State(state): State<Arc<AppState>>,
    Path(workspace_id): Path<String>,
    headers: HeaderMap,
) -> Result<Json<Value>, ApiError> {
    proxy_workspace_request(
        &state,
        &headers,
        reqwest::Method::GET,
        &membership_path(&workspace_id, None),
        None,
    )
    .await
}

/// Adds a persisted Workspace membership through the private Auth Service boundary.
#[utoipa::path(
    post,
    path = "/api/v1/workspaces/{workspace_id}/memberships",
    params(("workspace_id" = String, Path, description = "Workspace identifier")),
    request_body = Object,
    responses((status = 200, description = "Created workspace membership", body = Object))
)]
pub(crate) async fn create_workspace_membership(
    State(state): State<Arc<AppState>>,
    Path(workspace_id): Path<String>,
    headers: HeaderMap,
    Json(request): Json<Value>,
) -> Result<Json<Value>, ApiError> {
    proxy_workspace_request(
        &state,
        &headers,
        reqwest::Method::POST,
        &membership_path(&workspace_id, None),
        Some(request),
    )
    .await
}

/// Changes a persisted Workspace membership role through Auth Service.
#[utoipa::path(
    patch,
    path = "/api/v1/workspaces/{workspace_id}/memberships/{user_id}",
    params(
        ("workspace_id" = String, Path, description = "Workspace identifier"),
        ("user_id" = String, Path, description = "Stable user identifier")
    ),
    request_body = Object,
    responses((status = 200, description = "Updated workspace membership", body = Object))
)]
pub(crate) async fn update_workspace_membership(
    State(state): State<Arc<AppState>>,
    Path((workspace_id, user_id)): Path<(String, String)>,
    headers: HeaderMap,
    Json(request): Json<Value>,
) -> Result<Json<Value>, ApiError> {
    proxy_workspace_request(
        &state,
        &headers,
        reqwest::Method::PATCH,
        &membership_path(&workspace_id, Some(&user_id)),
        Some(request),
    )
    .await
}

/// Removes a persisted Workspace membership through Auth Service.
#[utoipa::path(
    delete,
    path = "/api/v1/workspaces/{workspace_id}/memberships/{user_id}",
    params(
        ("workspace_id" = String, Path, description = "Workspace identifier"),
        ("user_id" = String, Path, description = "Stable user identifier")
    ),
    responses((status = 200, description = "Deleted workspace membership", body = Object))
)]
pub(crate) async fn delete_workspace_membership(
    State(state): State<Arc<AppState>>,
    Path((workspace_id, user_id)): Path<(String, String)>,
    headers: HeaderMap,
) -> Result<Json<Value>, ApiError> {
    proxy_workspace_request(
        &state,
        &headers,
        reqwest::Method::DELETE,
        &membership_path(&workspace_id, Some(&user_id)),
        None,
    )
    .await
}
