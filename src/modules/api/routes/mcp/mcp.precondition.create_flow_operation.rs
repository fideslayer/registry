use std::sync::Arc;
use axum::{extract::State, http::HeaderMap, Json};

use super::super::flows_create_service::create_flow as create_flow_service;
use super::super::mcp_precondition_hash::flow_catalog_hash;
use super::{
    catalog::selected_flows_are_in_catalog, gateway_context::gateway_principal,
    request::McpFlowCreateRequest, validate_slash_references_module::validate_slash_references,
    McpFlowSelection,
};
use super::super::{
    load_flows, normalized_system_id, visible_flows, ApiError, AppState, CreateFlowRequest, Flow,
};

#[utoipa::path(
    post,
    path = "/api/v1/flows/create-after-discovery",
    operation_id = "create_flow_after_discovery",
    request_body = McpFlowCreateRequest,
    responses((status = 200, description = "Created flow after MCP read-before-mutation validation", body = Flow))
)]
/// Creates a Flow after validating the discovery capability and composition.
///
/// Prefer horizontal Mermaid flowcharts: `flowchart LR` (left to right) or `flowchart RL` (right to left), rather than TD/TB/BT, for readable Flow-page diagrams.
pub(crate) async fn create_flow_after_discovery(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Json(request): Json<McpFlowCreateRequest>,
) -> Result<Json<Flow>, ApiError> {
    let principal = gateway_principal(&state, &headers)?;
    let system_id = normalized_system_id(&request.system_id)?;
    let claims = super::verify_token(
        &state,
        &request.capability_token,
        chrono::Utc::now().timestamp(),
    )
    .map_err(|_error| ApiError::Forbidden)?;
    if claims.principal != principal.user_id
        || claims.workspace != principal.workspace_id
        || claims.catalog != request.catalog.trim().to_ascii_lowercase()
        || claims.source != "registry.list_flows"
        || claims.target != "registry.create_flow_after_discovery"
    {
        return Err(ApiError::Forbidden);
    }
    let (all_current_flows, current_flows) = state.with_db(|db| {
        let loaded_flows = load_flows(db)?;
        let flows = visible_flows(db, loaded_flows, &principal);
        let current_flows = flows
            .iter()
            .filter(|flow| flow.system_id.as_deref() == Some(system_id.as_str()))
            .cloned()
            .collect::<Vec<_>>();
        Ok((flows, current_flows))
    })?;
    let current_catalog = all_current_flows
        .iter()
        .map(|flow| McpFlowSelection {
            id: flow.id.clone(),
            name: flow.name.clone(),
        })
        .collect::<Vec<_>>();
    if claims.flows != flow_catalog_hash(&current_catalog) {
        return Err(ApiError::Forbidden);
    }
    let current_system_catalog = current_flows
        .iter()
        .map(|flow| McpFlowSelection {
            id: flow.id.clone(),
            name: flow.name.clone(),
        })
        .collect::<Vec<_>>();
    if !selected_flows_are_in_catalog(&request.selected_flows, &current_system_catalog) {
        return Err(ApiError::BadRequest(
            "selected_flows no longer match the authorized flow catalog".to_string(),
        ));
    }
    validate_slash_references(&request.instructions, &request.selected_flows)?;
    let flow = create_flow_service(
        &state,
        &headers,
        CreateFlowRequest {
            system_id: Some(system_id),
            name: request.name,
            instructions: request.instructions,
            mermaid_flowchart: request.mermaid_flowchart,
            report_ids: request.report_ids,
        },
    )
    .await?;
    Ok(Json(flow))
}
