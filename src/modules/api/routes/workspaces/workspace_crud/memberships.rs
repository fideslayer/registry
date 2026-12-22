use std::sync::Arc;

use axum::{
    extract::{Path, State},
    http::HeaderMap,
    Json,
};
use serde_json::Value;

use crate::modules::api::service::{
    workspaces_proxy::{membership_path, proxy_workspace_request},
    ApiError, AppState,
};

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
    proxy_workspace_request(&state, &headers, reqwest::Method::GET, &membership_path(&workspace_id, None), None).await
}

/// Owner-only. Adds a Workspace member; the body is `{"email", "role"}` or `{"user_id", "role"}`.
/// With `email`, the member is a pending invite until that address signs in and verifies it.
/// An invite is `pending` until it is claimed or expires. It expires 7 days after it is created or sent again.
/// An expired invite cannot be claimed. Claiming an invite deletes it, so it is single use.
/// No route sets `accepted` or `revoked` yet; the accept and revoke routes are follow-on work.
/// With `user_id`, the user must already exist. `role` is `owner` or `member`.
#[utoipa::path(
    post,
    path = "/api/v1/workspaces/{workspace_id}/memberships",
    params(("workspace_id" = String, Path, description = "Workspace identifier")),
    request_body(
        content = Object,
        description = "Invite by email (`{\"email\", \"role\"}`) or add an existing user (`{\"user_id\", \"role\"}`).",
        example = json!({"email": "teammate@example.com", "role": "member"})
    ),
    responses((status = 200, description = "Created workspace membership", body = Object))
)]
pub(crate) async fn create_workspace_membership(
    State(state): State<Arc<AppState>>,
    Path(workspace_id): Path<String>,
    headers: HeaderMap,
    Json(request): Json<Value>,
) -> Result<Json<Value>, ApiError> {
    proxy_workspace_request(&state, &headers, reqwest::Method::POST, &membership_path(&workspace_id, None), Some(request)).await
}

/// Changes a persisted Workspace membership role through Auth Service.
#[utoipa::path(
    patch,
    path = "/api/v1/workspaces/{workspace_id}/memberships/{user_id}",
    params((
        "workspace_id" = String, Path, description = "Workspace identifier"),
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
    proxy_workspace_request(&state, &headers, reqwest::Method::PATCH, &membership_path(&workspace_id, Some(&user_id)), Some(request)).await
}

/// Removes a persisted Workspace membership through Auth Service.
#[utoipa::path(
    delete,
    path = "/api/v1/workspaces/{workspace_id}/memberships/{user_id}",
    params((
        "workspace_id" = String, Path, description = "Workspace identifier"),
        ("user_id" = String, Path, description = "Stable user identifier")
    ),
    responses((status = 200, description = "Deleted workspace membership", body = Object))
)]
pub(crate) async fn delete_workspace_membership(
    State(state): State<Arc<AppState>>,
    Path((workspace_id, user_id)): Path<(String, String)>,
    headers: HeaderMap,
) -> Result<Json<Value>, ApiError> {
    proxy_workspace_request(&state, &headers, reqwest::Method::DELETE, &membership_path(&workspace_id, Some(&user_id)), None).await
}
