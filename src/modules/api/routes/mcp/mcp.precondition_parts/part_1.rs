use std::sync::Arc;

use axum::{extract::State, http::HeaderMap, Json};
use hmac::{Hmac, KeyInit, Mac};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sha2::Sha256;

use super::flows_create_service::create_flow as create_flow_service;
use super::mcp_context::verify_gateway_context;
use super::mcp_precondition_hash::flow_catalog_hash;

#[path = "../mcp.precondition.discovery.rs"]
/// Provides MCP Flow discovery capability behavior.
mod discovery;
#[path = "../precondition/validate_slash_references.rs"]
/// Validates Flow and Report directives during MCP Flow authoring.
mod validate_slash_references_module;
use super::{
    load_flows, mcp_error, normalized_system_id, visible_flows, ApiError, AppState,
    CreateFlowRequest, Flow, GatewayPrincipal, McpError,
};
pub(crate) use discovery::discovery_headers;
use validate_slash_references_module::validate_slash_references;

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
