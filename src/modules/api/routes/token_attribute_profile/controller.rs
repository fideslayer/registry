use std::sync::Arc;

use axum::{
    extract::State,
    http::{header, HeaderMap, StatusCode},
    Json,
};
use serde_json::Value;

use crate::modules::api::service::{bearer_token, ApiError, AppState};

/// Reads the signed-in user's User Custom Agent capability profile.
#[utoipa::path(
    get,
    path = "/api/v1/token-attribute-profile",
    responses((status = 200, description = "Token attribute profile", body = Object))
)]
pub(crate) async fn get_token_attribute_profile(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
) -> Result<Json<Value>, ApiError> {
    proxy_token_profile(&state, &headers, reqwest::Method::GET, None).await
}

/// Replaces the signed-in user's bounded User Custom Agent capability profile.
#[utoipa::path(
    put,
    path = "/api/v1/token-attribute-profile",
    request_body = Object,
    responses((status = 200, description = "Updated token attribute profile", body = Object))
)]
pub(crate) async fn put_token_attribute_profile(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Json(request): Json<Value>,
) -> Result<Json<Value>, ApiError> {
    proxy_token_profile(&state, &headers, reqwest::Method::PUT, Some(request)).await
}

/// Performs the `proxy_token_profile` internal operation.
async fn proxy_token_profile(
    state: &Arc<AppState>,
    headers: &HeaderMap,
    method: reqwest::Method,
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
                "{}/v1/me/custom-agent/capabilities",
                state.settings.user_management.auth_service_url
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
        StatusCode::NOT_FOUND => Err(ApiError::NO_TOKEN_PROFILE),
        StatusCode::CONFLICT | StatusCode::BAD_REQUEST | StatusCode::UNPROCESSABLE_ENTITY => {
            Err(ApiError::BadRequest(crate::modules::api::service::upstream_message(response).await?))
        }
        _ => Ok(Json(response.error_for_status()?.json().await?)),
    }
}
