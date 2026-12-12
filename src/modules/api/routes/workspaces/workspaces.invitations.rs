use std::sync::Arc;

use axum::{
    extract::{Path, State},
    http::HeaderMap,
    response::Response,
    Json,
};
use serde_json::Value;

use super::invitation_paths::invitation_path;
use crate::modules::api::service::{workspaces_proxy::proxy_workspace_request, ApiError, AppState};

/// Lists pending Workspace invitations through the private Auth Service boundary.
#[utoipa::path(
    get,
    path = "/api/v1/workspaces/{workspace_id}/invitations",
    params(("workspace_id" = String, Path, description = "Workspace identifier")),
    responses((status = 200, description = "Workspace invitations", body = [Object]))
)]
pub(crate) async fn list_workspace_invitations(
    State(state): State<Arc<AppState>>,
    Path(workspace_id): Path<String>,
    headers: HeaderMap,
) -> Result<Response, ApiError> {
    proxy_workspace_request(
        &state,
        &headers,
        reqwest::Method::GET,
        &invitation_path(&workspace_id, None),
        None,
    )
    .await
}

/// Creates a pending Workspace invitation through the private Auth Service boundary.
#[utoipa::path(
    post,
    path = "/api/v1/workspaces/{workspace_id}/invitations",
    params(("workspace_id" = String, Path, description = "Workspace identifier")),
    request_body = Object,
    responses((status = 201, description = "Created workspace invitation", body = Object))
)]
pub(crate) async fn create_workspace_invitation(
    State(state): State<Arc<AppState>>,
    Path(workspace_id): Path<String>,
    headers: HeaderMap,
    Json(request): Json<Value>,
) -> Result<Response, ApiError> {
    proxy_workspace_request(
        &state,
        &headers,
        reqwest::Method::POST,
        &invitation_path(&workspace_id, None),
        Some(request),
    )
    .await
}

/// Revokes a pending Workspace invitation through the private Auth Service boundary.
#[utoipa::path(
    delete,
    path = "/api/v1/workspaces/{workspace_id}/invitations/{invitation_id}",
    params(
        ("workspace_id" = String, Path, description = "Workspace identifier"),
        ("invitation_id" = String, Path, description = "Workspace invitation identifier")
    ),
    responses((status = 200, description = "Revoked workspace invitation", body = Object))
)]
pub(crate) async fn delete_workspace_invitation(
    State(state): State<Arc<AppState>>,
    Path((workspace_id, invitation_id)): Path<(String, String)>,
    headers: HeaderMap,
) -> Result<Response, ApiError> {
    proxy_workspace_request(
        &state,
        &headers,
        reqwest::Method::DELETE,
        &invitation_path(&workspace_id, Some(&invitation_id)),
        None,
    )
    .await
}
