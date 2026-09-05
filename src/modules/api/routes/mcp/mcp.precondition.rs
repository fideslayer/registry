use serde::{Deserialize, Serialize};

use super::mcp_context::verify_gateway_context;
use super::mcp_precondition_hash::flow_catalog_hash;

#[path = "mcp.precondition.capability_tokens.rs"]
/// Encodes and verifies stateless MCP capability tokens.
mod capability_tokens;
#[path = "mcp.precondition.catalog.rs"]
/// Checks selected Flow membership in the authorized catalog.
mod catalog;
#[path = "mcp.precondition.discovery.rs"]
/// Provides MCP Flow discovery capability behavior.
mod discovery;
#[path = "mcp.precondition.gateway_context.rs"]
/// Verifies trusted gateway request context for MCP authoring.
mod gateway_context;
#[path = "mcp.precondition.request.rs"]
/// Defines the validated request contract for MCP Flow authoring.
mod request;
#[path = "precondition/validate_slash_references.rs"]
/// Validates Flow and Report directives during MCP Flow authoring.
mod validate_slash_references_module;
use super::{mcp_error, ApiError, AppState, Flow, GatewayPrincipal, McpError};
pub(crate) use capability_tokens::{Claims, TOKEN_TTL_SECONDS, TOKEN_VERSION};
#[cfg(test)]
pub(crate) use capability_tokens::{encode_token, verify_encoded_token};
pub(crate) use capability_tokens::{mint_token, verify_token};
#[cfg(test)]
use catalog::selected_flows_are_in_catalog;
pub(crate) use discovery::discovery_headers;
use gateway_context::gateway_principal;
#[cfg(test)]
use validate_slash_references_module::validate_slash_references;

/// A Flow ID/name pair selected from discovery.
#[derive(Debug, Clone, Serialize, Deserialize, utoipa::ToSchema)]
pub(crate) struct McpFlowSelection {
    /// Stable Flow identifier returned by discovery.
    pub(crate) id: String,
    /// Exact Flow name used by slash composition references.
    pub(crate) name: String,
}

#[path = "mcp.precondition.create_flow_operation.rs"]
/// Owns the validated MCP Flow creation route operation.
mod create_flow_operation;
pub(crate) use create_flow_operation::{
    __path_create_flow_after_discovery, create_flow_after_discovery,
};

#[cfg(test)]
#[path = "mcp.precondition.tests.rs"]
mod tests;
