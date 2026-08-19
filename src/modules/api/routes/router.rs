use std::sync::Arc;

use axum::{
    http::{header, HeaderValue, Method},
    Router,
};
use tower_http::{
    cors::{AllowOrigin, CorsLayer},
    trace::TraceLayer,
};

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

/// Settings route composition.
#[path = "settings/router.rs"]
mod settings;
/// System route composition.
#[path = "systems/router.rs"]
mod systems;
/// Token attribute profile route composition.
#[path = "token_attribute_profile/router.rs"]
mod token_attribute_profile;
/// Validation route composition.
#[path = "validations/router.rs"]
mod validations;
/// Workspace route composition.
#[path = "workspaces/router.rs"]
mod workspaces;

/// Builds the product API server router.
pub fn build_router(state: Arc<AppState>) -> Router {
    let product_router = Router::new().nest("/api/v1", product_api_routes());

    let cors = cors_layer(&state.settings.cors_allowed_origins);
    product_router
        .merge(artifacts::router())
        .merge(health::router())
        .merge(mcp::router())
        .merge(openapi::router())
        .layer(cors)
        .layer(TraceLayer::new_for_http().make_span_with(crate::telemetry::request_span))
        .with_state(state)
}

/// Builds a restrictive CORS layer from configured browser origins.
fn cors_layer(allowed_origins: &[String]) -> CorsLayer {
    let origins = allowed_origins
        .iter()
        .filter_map(|origin| origin.parse::<HeaderValue>().ok())
        .collect::<Vec<_>>();
    CorsLayer::new()
        .allow_origin(AllowOrigin::list(origins))
        .allow_methods([Method::GET, Method::POST, Method::PUT, Method::DELETE])
        .allow_headers(allowed_request_headers())
}

/// Returns the browser request headers allowed by the protected API CORS policy.
pub(crate) const fn allowed_request_headers() -> [header::HeaderName; 3] {
    [
        header::AUTHORIZATION,
        header::CONTENT_TYPE,
        header::HeaderName::from_static("traceparent"),
    ]
}

/// Builds the canonical versioned product API routes.
fn product_api_routes() -> Router<Arc<AppState>> {
    Router::new()
        .merge(client_auth_diagnostics::router().with_state::<Arc<AppState>>(()))
        .merge(flows::router())
        .merge(reports::router())
        .merge(runs::router())
        .merge(settings::router())
        .merge(workspaces::router())
        .merge(systems::router())
        .merge(token_attribute_profile::router())
        .merge(validations::router())
}
