use axum::{extract::Path, http::HeaderMap};
use validify::Validify;

use super::{ApiError, AppState, Arc, Flow, Json, State, UpdateFlowRequest};
use crate::modules::api::service::flows_update_service::update_flow as update_flow_service;

/// Updates one persisted standalone or composite Flow after authorization for its owning System.
///
/// Before authoring `instructions`, list the authorized workspace's existing Flows. In an MCP client, call
/// `registry__list_flows`; when a requested prerequisite (such as sign-in, email OTP, setup, or
/// navigation) has an existing Flow, compose it with its exact `/flow-name` token rather than
/// replacing it with generic prose. A `/flow-name` string in `instructions` calls the Flow named
/// `flow-name` in textual order before the next instruction. The reference is a Flow-composition
/// token, not a URL; target-specific access instructions belong to the selected Registry-owned
/// Environment.
///
/// Prefer horizontal Mermaid flowcharts: `flowchart LR` (left to right) or
/// `flowchart RL` (right to left), rather than TD/TB/BT, for readable Flow-page diagrams.
#[utoipa::path(
    put,
    path = "/api/v1/flows/{flow_id}",
    params(("flow_id" = String, Path, description = "Persisted Flow identifier")),
    request_body = UpdateFlowRequest,
    responses(
        (status = 200, description = "Updated Flow", body = Flow),
        (status = 404, description = "Flow not found")
    )
)]
pub(crate) async fn update_flow(
    State(state): State<Arc<AppState>>,
    Path(flow_id): Path<String>,
    headers: HeaderMap,
    Json(mut request): Json<UpdateFlowRequest>,
) -> Result<Json<Flow>, ApiError> {
    request
        .validify()
        .map_err(|error| ApiError::BadRequest(error.to_string()))?;
    Ok(Json(
        update_flow_service(&state, &headers, &flow_id, request).await?,
    ))
}

#[cfg(test)]
#[path = "update.controller_tests.rs"]
mod tests;
