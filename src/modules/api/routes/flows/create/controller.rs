use axum::http::HeaderMap;

use super::{ApiError, AppState, Arc, CreateFlowRequest, Flow, Json, State};
use crate::modules::api::service::flows_create_service::create_flow as create_flow_service;

/// Creates a flow for an authorized System editor.
#[utoipa::path(
    post,
    path = "/api/v1/flows",
    request_body = CreateFlowRequest,
    responses((status = 200, description = "Created flow", body = Flow))
)]
pub(crate) async fn create_flow(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Json(request): Json<CreateFlowRequest>,
) -> Result<Json<Flow>, ApiError> {
    Ok(Json(create_flow_service(&state, &headers, request).await?))
}

#[cfg(test)]
#[path = "controller_tests.rs"]
mod tests;
