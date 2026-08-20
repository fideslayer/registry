use std::sync::Arc;

use axum::{routing::post, Router};

use crate::modules::api::service::{create_mcp_flow, discover_mcp_flows, mcp, AppState};

/// Builds every MCP Gateway-owned Registry route.
pub(crate) fn router() -> Router<Arc<AppState>> {
    Router::new()
        .route("/mcp", post(mcp))
        .route("/api/v1/mcp/flows/discover", post(discover_mcp_flows))
        .route("/api/v1/mcp/flows/create", post(create_mcp_flow))
}
