use std::sync::Arc;

use axum::{routing::post, Router};

use crate::modules::api::service::{mcp, AppState};

/// Builds every MCP Gateway-owned Registry route.
pub(crate) fn router() -> Router<Arc<AppState>> {
    Router::new().route("/mcp", post(mcp))
}
