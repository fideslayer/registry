use axum::http::HeaderMap;

use super::{ApiError, AppState, Arc, CreateFlowRequest, Flow, Json, State};
use crate::modules::api::service::flows_create_service::create_flow as create_flow_service;

/// Creates an environment-agnostic standalone or composite Flow; `/flow-name` in `instructions` calls a named Flow.
///
/// A Flow can stand alone or compose other Flows. Before authoring `instructions`, list the authorized
/// workspace's existing Flows. In an MCP client, call `registry__list_flows`; when a requested
/// prerequisite (such as sign-in, email OTP, setup, or navigation) has an existing Flow, compose it
/// with its exact `/flow-name` token rather than replacing it with generic prose. Each `/flow-name`
/// reference calls the Flow named `flow-name` in textual order before the next instruction. The
/// reference is a composition token, not a URL. Do not include target URLs, hostnames, ports,
/// deployment names, credentials, or execution location in `instructions`; the selected Registry-owned
/// Environment supplies target-specific access instructions when a Run is created.
#[utoipa::path(
    post,
    path = "/api/v1/flows",
    extensions(("x-mcp-hide" = json!(true))),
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
