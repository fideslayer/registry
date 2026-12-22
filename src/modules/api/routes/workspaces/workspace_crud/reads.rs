use std::sync::Arc;

use axum::{
    extract::{Path, State},
    http::HeaderMap,
    Json,
};
use serde_json::Value;

use crate::modules::api::service::{
    workspaces_proxy::{proxy_workspace_request, workspace_path},
    ApiError, AppState,
};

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
