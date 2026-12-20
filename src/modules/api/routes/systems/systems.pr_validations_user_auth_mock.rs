//! Auth Service routes for user session tokens: verify, workspace roles and workspace view.
use axum::{
    http::{HeaderMap, StatusCode},
    routing::{get, post},
    Json, Router,
};
use serde_json::{json, Value};

/// Answers the user-token routes that the switch and record tests call.
pub(super) fn user_routes() -> Router {
    Router::new()
        .route("/v1/verify", post(verify_user))
        .route("/v1/workspace-roles", post(workspace_roles))
        .route(
            "/v1/service/workspace-actions/check",
            post(workspace_action_check),
        )
        .route("/v1/workspaces/{workspace_id}", get(workspace_view))
}

/// Verifies user session tokens. `stale-owner` carries an owner claim that the database refutes.
async fn verify_user(headers: HeaderMap) -> Result<Json<Value>, StatusCode> {
    let bearer = headers
        .get("authorization")
        .and_then(|value| value.to_str().ok());
    let (sub, role, workspace) = match bearer {
        Some("Bearer allowed") => ("auth0|editor", "member", "workspace-main"),
        Some("Bearer owner-token") => ("auth0|owner", "owner", "workspace-main"),
        Some("Bearer stale-owner") => ("auth0|stale", "owner", "workspace-main"),
        Some("Bearer viewer") => ("auth0|viewer", "member", "workspace-main"),
        Some("Bearer other-owner") => ("auth0|other", "owner", "other-workspace"),
        Some("Bearer broken-roles") => ("auth0|broken", "owner", "workspace-main"),
        _ => return Err(StatusCode::UNAUTHORIZED),
    };
    Ok(Json(json!({
        "user_id": sub, "auth0_sub": sub, "email": null, "email_verified": true,
        "workspace_ids": [workspace],
        "workspace_roles": {workspace: role}
    })))
}

/// Answers the database check: only `auth0|owner` is an owner of `workspace-main`.
async fn workspace_roles(
    headers: HeaderMap,
    Json(body): Json<Value>,
) -> Result<Json<Value>, StatusCode> {
    let key = headers
        .get("x-auth-service-key")
        .and_then(|value| value.to_str().ok());
    if key != Some("registry-secret") {
        return Err(StatusCode::UNAUTHORIZED);
    }
    if body["user_id"] == "auth0|broken" {
        return Err(StatusCode::INTERNAL_SERVER_ERROR);
    }
    let role = if body["user_id"] == "auth0|owner" {
        "owner"
    } else {
        "member"
    };
    Ok(Json(json!({"workspace_roles": {"workspace-main": role}})))
}

/// Lets any test bearer read the workspace, as a member would.
async fn workspace_view(headers: HeaderMap) -> Result<Json<Value>, StatusCode> {
    match headers
        .get("authorization")
        .and_then(|value| value.to_str().ok())
    {
        Some("Bearer allowed" | "Bearer owner-token" | "Bearer stale-owner") => {
            Ok(Json(json!({"id": "workspace-main"})))
        }
        _ => Err(StatusCode::UNAUTHORIZED),
    }
}

/// Answers the persisted action check: only `auth0|owner` may do any action, like the real owner role.
async fn workspace_action_check(
    headers: HeaderMap,
    Json(body): Json<Value>,
) -> Result<Json<Value>, StatusCode> {
    let key = headers
        .get("x-auth-service-key")
        .and_then(|value| value.to_str().ok());
    if key != Some("registry-secret") {
        return Err(StatusCode::UNAUTHORIZED);
    }
    Ok(Json(json!({"allow": body["subject_id"] == "auth0|owner"})))
}
