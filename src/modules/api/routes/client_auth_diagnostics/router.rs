use axum::{extract::DefaultBodyLimit, routing::post, Router};
use std::sync::Arc;

use crate::modules::api::service::{
    ingest_attributed_client_auth_diagnostic, ingest_client_auth_diagnostic, AppState,
    DiagnosticAuthState, MAX_DIAGNOSTIC_BODY_BYTES,
};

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
#[path = "tests/router_server.rs"]
mod router_test_server;
#[cfg(test)]
#[path = "tests/router.rs"]
mod tests;
#[cfg(test)]
#[path = "tests/trace_export.rs"]
mod trace_export_tests;

/// Builds the separately authenticated route using only Auth Service verification state.
pub(crate) fn attributed_router() -> Router<Arc<AppState>> {
    authenticated_router()
}

/// Shares the bounded route between production and isolated authentication tests.
fn authenticated_router<S>() -> Router<S>
where
    S: Clone + Send + Sync + 'static,
    DiagnosticAuthState: axum::extract::FromRef<S>,
{
    Router::new()
        .route(
            "/client-auth/diagnostics/attributed",
            post(ingest_attributed_client_auth_diagnostic),
        )
        .layer(DefaultBodyLimit::max(MAX_DIAGNOSTIC_BODY_BYTES))
}

#[cfg(test)]
#[path = "tests/attribution_support.rs"]
mod attribution_test_support;
#[cfg(test)]
#[path = "tests/attribution.rs"]
mod attribution_tests;
