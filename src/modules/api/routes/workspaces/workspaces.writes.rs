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

/// Creates a Workspace through the Auth Service boundary.
pub(crate) async fn create_workspace(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Json(request): Json<Value>,
) -> Result<Json<Value>, ApiError> {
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
pub(crate) async fn update_workspace(
    State(state): State<Arc<AppState>>,
    Path(workspace_id): Path<String>,
    headers: HeaderMap,
    Json(request): Json<Value>,
) -> Result<Json<Value>, ApiError> {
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
pub(crate) async fn archive_workspace(
    State(state): State<Arc<AppState>>,
    Path(workspace_id): Path<String>,
    headers: HeaderMap,
) -> Result<Json<Value>, ApiError> {
    proxy_workspace_request(
        &state,
        &headers,
        reqwest::Method::POST,
        &format!("{}/archive", workspace_path(&workspace_id)),
        None,
    )
    .await
}
