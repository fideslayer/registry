use axum::{extract::DefaultBodyLimit, routing::post, Router};

use crate::modules::api::service::{ingest_client_auth_diagnostic, MAX_DIAGNOSTIC_BODY_BYTES};

/// Builds the credential-free browser client-auth diagnostic route.
pub(crate) fn router() -> Router {
    Router::new()
        .route(
            "/client-auth/diagnostics",
            post(ingest_client_auth_diagnostic),
        )
        .layer(DefaultBodyLimit::max(MAX_DIAGNOSTIC_BODY_BYTES))
}

#[cfg(test)]
#[path = "router_test_server.rs"]
mod router_test_server;
#[cfg(test)]
#[path = "router_tests.rs"]
mod tests;
