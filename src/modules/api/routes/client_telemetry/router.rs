use std::sync::Arc;

use axum::{extract::DefaultBodyLimit, extract::FromRef, routing::post, Extension, Router};

use crate::modules::api::service::{
    ingest_client_telemetry, DiagnosticAuthState, Relay, MAX_BODY_BYTES,
};

/// Builds the authenticated browser telemetry relay route.
pub(crate) fn router<S>() -> Router<S>
where
    S: Clone + Send + Sync + 'static,
    DiagnosticAuthState: FromRef<S>,
{
    relay_router(Arc::new(Relay::from_env()))
}

/// Binds the bounded route to one relay, so tests can supply their own.
pub(crate) fn relay_router<S>(relay: Arc<Relay>) -> Router<S>
where
    S: Clone + Send + Sync + 'static,
    DiagnosticAuthState: FromRef<S>,
{
    Router::new()
        .route("/client-telemetry", post(ingest_client_telemetry))
        .layer(DefaultBodyLimit::max(MAX_BODY_BYTES))
        .layer(Extension(relay))
}

#[cfg(test)]
#[path = "tests/access.rs"]
mod access_tests;
#[cfg(test)]
#[path = "tests/auth_mock.rs"]
mod auth_mock;
#[cfg(test)]
#[path = "tests/failures.rs"]
mod failure_tests;
#[cfg(test)]
#[path = "tests/helpers/fixtures.rs"]
mod fixtures;
#[cfg(test)]
#[path = "tests/forwarding.rs"]
mod forwarding_tests;
#[cfg(test)]
#[path = "tests/helpers/harness.rs"]
mod harness;
#[cfg(test)]
#[path = "tests/errors/refusal_limits.rs"]
mod refusal_limit_tests;
#[cfg(test)]
#[path = "tests/errors/refusals.rs"]
mod refusal_tests;
#[cfg(test)]
#[path = "tests/schema.rs"]
mod schema_tests;
#[cfg(test)]
#[path = "tests/helpers/support.rs"]
mod support;
#[cfg(test)]
#[path = "tests/trace_binding.rs"]
mod trace_binding;
