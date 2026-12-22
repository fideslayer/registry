use std::sync::Arc;

use axum::{
    http::{header, HeaderMap, StatusCode},
    Json,
};
use percent_encoding::{utf8_percent_encode, NON_ALPHANUMERIC};
use serde_json::Value;

use crate::modules::api::service::{bearer_token, ApiError, AppState};

/// Builds the Auth Service path for a single Workspace.
pub(crate) fn workspace_path(workspace_id: &str) -> String {
    format!(
        "/v1/workspaces/{}",
        utf8_percent_encode(workspace_id, NON_ALPHANUMERIC),
    )
}

/// Builds the Auth Service path for a Workspace membership collection or member.
pub(crate) fn membership_path(workspace_id: &str, user_id: Option<&str>) -> String {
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

/// Forwards a Workspace request to Auth Service, which owns canonical Workspace state.
///
/// The caller bearer token is forwarded so Auth Service makes the authorization
/// decision; the shared service key stays server-side and is never returned to
/// the caller. Auth Service status codes are mapped onto the documented product
/// API errors.
pub(crate) async fn proxy_workspace_request(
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
        StatusCode::UNAUTHORIZED => Err(crate::modules::api::service::refused_credential(&state.client, &state.settings.user_management.auth_service_url, &state.settings.user_management.auth_service_api_key).await),
        StatusCode::FORBIDDEN => Err(ApiError::Forbidden),
        StatusCode::NOT_FOUND => Err(ApiError::NO_WORKSPACE),
        StatusCode::CONFLICT => Err(ApiError::Conflict(crate::modules::api::service::upstream_message(response).await?)),
        StatusCode::BAD_REQUEST => Err(ApiError::BadRequest(crate::modules::api::service::upstream_message(response).await?)),
        _ => Ok(Json(response.error_for_status()?.json().await?)),
    }
}
