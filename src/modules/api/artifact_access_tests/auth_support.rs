use std::sync::Arc;

use axum::{
    extract::{Path, State},
    http::{HeaderMap, StatusCode},
    response::Response,
    routing::post,
    Json, Router,
};
use serde_json::{json, Value};

use super::*;

/// Auth Service mock: the bearer `member-<workspace>` is a member of `<workspace>` only, and the
/// gateway subject `user-<workspace>` likewise.
pub(crate) struct AuthMock {
    url: String,
    server: tokio::task::JoinHandle<()>,
}

impl AuthMock {
    /// Settings that point Registry at this mock.
    pub(crate) fn settings(&self) -> UserManagementSettings {
        UserManagementSettings {
            auth_service_url: self.url.clone(),
            auth_service_api_key: "registry-secret".to_string(),
        }
    }
}

impl Drop for AuthMock {
    fn drop(&mut self) {
        self.server.abort();
    }
}

fn member_workspace(headers: &HeaderMap) -> Option<String> {
    let value = headers.get("authorization")?.to_str().ok()?;
    value.strip_prefix("Bearer member-").map(str::to_string)
}

async fn verify(headers: HeaderMap) -> Result<Json<Value>, StatusCode> {
    let workspace = member_workspace(&headers).ok_or(StatusCode::UNAUTHORIZED)?;
    Ok(Json(json!({
        "user_id": format!("user-{workspace}"),
        "auth0_sub": format!("auth0|{workspace}"),
        "email": null,
        "email_verified": false,
        "workspace_ids": [workspace]
    })))
}

async fn authorize(headers: HeaderMap, Json(body): Json<Value>) -> Json<Value> {
    let allow = member_workspace(&headers)
        .is_some_and(|workspace| body["resource"]["workspace_id"] == workspace.as_str());
    Json(json!({ "allow": allow }))
}

async fn check_action(Json(body): Json<Value>) -> Json<Value> {
    let workspace = body["workspace_id"].as_str().unwrap_or_default();
    let allow = body["subject_id"] == format!("user-{workspace}").as_str();
    Json(json!({ "allow": allow }))
}

pub(crate) async fn start_auth_mock() -> AuthMock {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("auth listener");
    let url = format!("http://{}", listener.local_addr().expect("auth address"));
    let router = Router::new()
        .route("/v1/verify", post(verify))
        .route("/v1/authorize", post(authorize))
        .route("/v1/service/workspace-actions/check", post(check_action));
    let server = tokio::spawn(async move {
        axum::serve(listener, router)
            .await
            .expect("auth mock serves");
    });
    AuthMock { url, server }
}

/// Calls the artifact route handler.
pub(crate) async fn get_artifact(
    state: &Arc<AppState>,
    path: &str,
    headers: HeaderMap,
) -> Result<Response, ApiError> {
    artifact(State(Arc::clone(state)), headers, Path(path.to_string())).await
}
