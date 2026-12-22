#[path = "dispatch/request.rs"]
/// Defines the incoming MCP JSON-RPC request contract.
mod request;
#[path = "dispatch/response.rs"]
/// Defines outgoing MCP JSON-RPC response and error contracts.
mod response;
#[path = "tool/tool.rs"]
/// Defines product-facing MCP tool descriptors.
mod tool;

pub(crate) use request::McpRequest;
pub(crate) use response::{McpError, McpResponse};
pub(crate) use tool::McpTool;
