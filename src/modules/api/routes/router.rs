use std::sync::Arc;

use axum::Router;

use crate::modules::api::service::AppState;

/// Artifact route composition.
#[path = "artifacts/router.rs"]
mod artifacts;
/// Browser client-auth diagnostic route composition.
#[path = "client_auth_diagnostics/router.rs"]
mod client_auth_diagnostics;
/// Flow route composition.
#[path = "flows/router.rs"]
mod flows;
/// Health route composition.
#[path = "health/router.rs"]
mod health;
/// MCP Gateway route composition.
#[path = "mcp/router.rs"]
mod mcp;
/// `OpenAPI` route composition.
#[path = "openapi/router.rs"]
mod openapi;
/// Report route composition.
#[path = "reports/router.rs"]
mod reports;
/// Run route composition.
#[path = "runs/router.rs"]
mod runs;

/// Response compression policy.
#[path = "router_setup/compression.rs"]
mod compression;
/// Browser CORS policy construction.
#[path = "router_setup/cors.rs"]
mod cors;
/// Versioned product API route composition.
#[path = "router_setup/product_api.rs"]
mod product_api;
/// `RunSuite` route composition.
#[path = "run_suites/router.rs"]
mod run_suites;
/// Settings route composition.
#[path = "settings/router.rs"]
mod settings;
/// System route composition.
#[path = "systems/router.rs"]
mod systems;
/// Token attribute profile route composition.
#[path = "token_attribute_profile/router.rs"]
mod token_attribute_profile;
/// Workspace route composition.
#[path = "workspaces/router.rs"]
mod workspaces;

/// Builds the product API server router.
pub fn build_router(state: Arc<AppState>) -> Router {
    build_router_with(state, Router::new())
}

/// Builds the router with `extra` routes under the same layers (tests use it for a panic route).
pub(crate) fn build_router_with(state: Arc<AppState>, extra: Router<Arc<AppState>>) -> Router {
    let product_router = Router::new().nest("/api/v1", product_api::routes());

    let cors = cors::cors_layer(&state.settings.cors_allowed_origins);
    product_router
        .merge(artifacts::router())
        .merge(health::router())
        .merge(mcp::router())
        .merge(openapi::router())
        .merge(extra)
        .layer(compression::json_compression_layer())
        .layer(cors)
        .layer(crate::telemetry::trace_layer())
        .with_state(state)
}

/// Returns the browser request headers allowed by the protected API CORS policy.
#[cfg(test)]
pub(crate) const fn allowed_request_headers() -> [axum::http::header::HeaderName; 3] {
    cors::allowed_request_headers()
}
