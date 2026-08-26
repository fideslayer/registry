use std::sync::Arc;

use axum::{extract::State, http::HeaderMap, Json};
use hmac::{Hmac, KeyInit, Mac};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sha2::Sha256;

use super::flows_create_service::create_flow as create_flow_service;
use super::mcp_context::verify_gateway_context;
use super::mcp_precondition_hash::flow_catalog_hash;

#[path = "mcp.precondition.discovery.rs"]
/// Provides MCP Flow discovery capability behavior.
mod discovery;
use super::{
    load_flows, mcp_error, normalized_system_id, visible_flows, ApiError, AppState,
    CreateFlowRequest, Flow, GatewayPrincipal, McpError,
};
pub(crate) use discovery::discovery_headers;

/// A Flow ID/name pair selected from discovery.
#[derive(Debug, Clone, Serialize, Deserialize, utoipa::ToSchema)]
pub(crate) struct McpFlowSelection {
    /// Stable Flow identifier returned by discovery.
    pub(crate) id: String,
    /// Exact Flow name used by slash composition references.
    pub(crate) name: String,
}

#[derive(Debug, Deserialize, utoipa::ToSchema)]
/// Creates a Flow after validating a prior discovery capability.
pub(crate) struct McpFlowCreateRequest {
    /// Signed capability returned by discovery.
    pub(crate) capability_token: String,
    /// System that owns the new Flow.
    pub(crate) system_id: String,
    #[serde(default = "default_catalog")]
    /// Catalog kind bound to the capability.
    pub(crate) catalog: String,
    /// Existing Flows selected by the agent for composition.
    pub(crate) selected_flows: Vec<McpFlowSelection>,
    /// Optional explicit name for the new Flow.
    pub(crate) name: Option<String>,
    /// New Flow instructions and ordered slash references.
    pub(crate) skill: String,
    /// Optional Mermaid documentation for the new Flow.
    pub(crate) mermaid_flowchart: Option<String>,
    #[serde(default)]
    /// Reports attached to the new Flow.
    pub(crate) report_ids: Vec<String>,
    #[serde(flatten)]
    /// Forward-compatible fields reserved for future precondition policies.
    pub(crate) _future: std::collections::HashMap<String, Value>,
}

/// Supplies the default Flow catalog name.
fn default_catalog() -> String {
    "flows".to_string()
}

#[utoipa::path(
    post,
    path = "/api/v1/flows/create-after-discovery",
    operation_id = "create_flow_after_discovery",
    request_body = McpFlowCreateRequest,
    responses((status = 200, description = "Created flow after MCP read-before-mutation validation", body = Flow))
)]
/// Creates a Flow after validating the discovery capability and composition.
pub(crate) async fn create_flow_after_discovery(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Json(request): Json<McpFlowCreateRequest>,
) -> Result<Json<Flow>, ApiError> {
    let principal = gateway_principal(&state, &headers)?;
    let system_id = normalized_system_id(&request.system_id)?;
    let claims = verify_token(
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
    validate_slash_references(&request.skill, &request.selected_flows)?;
    let flow = create_flow_service(
        &state,
        &headers,
        CreateFlowRequest {
            system_id: Some(system_id),
            name: request.name,
            skill: request.skill,
            mermaid_flowchart: request.mermaid_flowchart,
            report_ids: request.report_ids,
        },
    )
    .await?;
    Ok(Json(flow))
}

/// Verifies the trusted gateway context and returns its principal.
fn gateway_principal(state: &AppState, headers: &HeaderMap) -> Result<GatewayPrincipal, ApiError> {
    let secret = state
        .settings
        .mcp_gateway_context_secret
        .as_deref()
        .ok_or_else(|| {
            ApiError::Configuration(
                "MCP_GATEWAY_CONTEXT_SECRET is required for MCP flow authoring".to_string(),
            )
        })?;
    verify_gateway_context(headers, secret, chrono::Utc::now().timestamp())
        .map_err(|_error| ApiError::Forbidden)
}

include!("mcp.precondition.tokens.rs");

/// Checks that every selected Flow came from the discovery catalog.
fn selected_flows_are_in_catalog(
    selected: &[McpFlowSelection],
    catalog: &[McpFlowSelection],
) -> bool {
    selected.iter().all(|flow| {
        catalog
            .iter()
            .any(|allowed| allowed.id == flow.id && allowed.name == flow.name)
    })
}

/// Checks that every slash reference names a selected Flow.
fn validate_slash_references(skill: &str, selected: &[McpFlowSelection]) -> Result<(), ApiError> {
    let names: std::collections::HashSet<&str> =
        selected.iter().map(|flow| flow.name.as_str()).collect();
    for word in skill
        .split_whitespace()
        .filter(|word| word.starts_with('/') && !word.starts_with("/report:"))
    {
        let reference = word.trim_matches(|character: char| {
            !character.is_ascii_alphanumeric() && !matches!(character, '/' | '-' | '_' | '.')
        });
        let Some(reference_name) = reference.strip_prefix('/') else {
            return Err(ApiError::BadRequest(
                "slash references must name selected catalog flows".to_string(),
            ));
        };
        if reference_name.is_empty()
            || !reference_name
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.'))
            || !names.contains(reference_name)
        {
            return Err(ApiError::BadRequest(
                "slash references must name selected catalog flows".to_string(),
            ));
        }
    }
    Ok(())
}

#[cfg(test)]
#[path = "mcp.precondition.tests.rs"]
mod tests;
