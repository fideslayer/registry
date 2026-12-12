use std::sync::Arc;

use axum::{
    extract::{Path, State},
    http::HeaderMap,
    response::Response,
    Json,
};
use serde_json::Value;

use crate::modules::api::service::{
    workspaces_proxy::{proxy_workspace_request, workspace_path},
    ApiError, AppState,
};

/// Creates a Workspace through the Auth Service boundary.
#[utoipa::path(
    post,
    path = "/api/v1/workspaces",
    request_body = Object,
    responses((status = 200, description = "Created workspace", body = Object))
)]
pub(crate) async fn create_workspace(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Json(request): Json<Value>,
) -> Result<Response, ApiError> {
    proxy_workspace_request(
        &state,
        &headers,
        reqwest::Method::POST,
        "/v1/workspaces",
        Some(request),
    )
    .await
}

/// Updates a Workspace after Auth Service confirms the caller may administer it.
#[utoipa::path(
    patch,
    path = "/api/v1/workspaces/{workspace_id}",
    params(("workspace_id" = String, Path, description = "Workspace identifier")),
    request_body = Object,
    responses((status = 200, description = "Updated workspace", body = Object))
)]
pub(crate) async fn update_workspace(
    State(state): State<Arc<AppState>>,
    Path(workspace_id): Path<String>,
    headers: HeaderMap,
    Json(request): Json<Value>,
) -> Result<Response, ApiError> {
    proxy_workspace_request(
        &state,
        &headers,
        reqwest::Method::PATCH,
        &workspace_path(&workspace_id),
        Some(request),
    )
    .await
}

/// Archives a Workspace, the safe retirement path Auth Service exposes in place
/// of a destructive delete.
///
/// Auth Service answers `409` when archiving would leave the caller without an
/// active Workspace; that conflict is surfaced to the caller unchanged.
#[utoipa::path(
    post,
    path = "/api/v1/workspaces/{workspace_id}/archive",
    params(("workspace_id" = String, Path, description = "Workspace identifier")),
    responses(
        (status = 200, description = "Archived workspace", body = Object),
        (status = 409, description = "Archiving would remove the caller's last active workspace")
    )
)]
pub(crate) async fn archive_workspace(
    State(state): State<Arc<AppState>>,
    Path(workspace_id): Path<String>,
    headers: HeaderMap,
) -> Result<Response, ApiError> {
    proxy_workspace_request(
        &state,
        &headers,
        reqwest::Method::POST,
        &format!("{}/archive", workspace_path(&workspace_id)),
        None,
    )
    .await
}
