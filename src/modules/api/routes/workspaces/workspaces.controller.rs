use std::sync::Arc;

use axum::{
    extract::{Path, State},
    http::{header, HeaderMap, StatusCode},
    Json,
};
use percent_encoding::{utf8_percent_encode, NON_ALPHANUMERIC};
use serde_json::Value;

use crate::modules::api::service::{bearer_token, ApiError, AppState};

/// Lists workspaces the authenticated caller may access through Auth Service.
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

fn workspace_path(workspace_id: &str) -> String {
    format!(
        "/v1/workspaces/{}",
        utf8_percent_encode(workspace_id, NON_ALPHANUMERIC),
    )
}

fn membership_path(workspace_id: &str, user_id: Option<&str>) -> String {
    let workspace_id = utf8_percent_encode(workspace_id, NON_ALPHANUMERIC);
    user_id.map_or_else(
        || format!("/v1/workspaces/{workspace_id}/memberships"),
        |user_id| {
            format!(
                "/v1/workspaces/{workspace_id}/memberships/{}",
                utf8_percent_encode(user_id, NON_ALPHANUMERIC),
            )
        },
    )
}

async fn proxy_workspace_request(
    state: &Arc<AppState>,
    headers: &HeaderMap,
    method: reqwest::Method,
    path: &str,
    body: Option<Value>,
) -> Result<Json<Value>, ApiError> {
    state.settings.user_management.validate_for_startup()?;
    let token = bearer_token(headers)?;
    let mut trace_headers = HeaderMap::new();
    crate::telemetry::inject_current_context(&mut trace_headers);
    let request = state
        .client
        .request(
            method,
            format!(
                "{}{}",
                state.settings.user_management.auth_service_url, path
            ),
        )
        .header(header::AUTHORIZATION, format!("Bearer {token}"))
        .header(
            "X-Auth-Service-Key",
            &state.settings.user_management.auth_service_api_key,
        )
        .headers(trace_headers);
    let response = match body {
        Some(body) => request.json(&body).send().await?,
        None => request.send().await?,
    };
    match response.status() {
        StatusCode::UNAUTHORIZED => Err(ApiError::Unauthorized),
        StatusCode::FORBIDDEN => Err(ApiError::Forbidden),
        StatusCode::NOT_FOUND => Err(ApiError::NotFound),
        StatusCode::CONFLICT | StatusCode::BAD_REQUEST => {
            Err(ApiError::BadRequest(response.text().await?))
        }
        _ => Ok(Json(response.error_for_status()?.json().await?)),
    }
}
