use std::sync::{atomic::AtomicUsize, Arc, Mutex};

use axum::{routing::post, Router};
use opentelemetry_sdk::logs::InMemoryLogExporter;
use tracing::instrument::WithSubscriber;

#[path = "capture.rs"]
/// Captures forwarded spans and stdout.
mod capture;

pub(super) use super::fixtures::{memory_sink, span};
pub(super) use capture::{Capture, Stdout};

use super::{
    auth_mock::verify,
    harness::{serve, Harness},
};
use crate::{
    modules::api::service::{DiagnosticAuthState, Relay, UserManagementSettings},
    telemetry::web::WebSink,
};

/// Starts a relay with an in-memory sink.
pub(super) async fn start() -> Harness {
    let (sink, spans, logs) = memory_sink();
    start_with(sink, spans, logs).await
}

/// Starts a relay with the given sink.
pub(super) async fn start_with(
    sink: WebSink,
    spans: Capture,
    logs: InMemoryLogExporter,
) -> Harness {
    let verifications = Arc::new(AtomicUsize::new(0));
    let auth = serve(
        Router::new()
            .route("/v1/verify", post(verify))
            .with_state(Arc::clone(&verifications)),
    )
    .await;
    let state = DiagnosticAuthState {
        client: reqwest::Client::new(),
        settings: UserManagementSettings {
            auth_service_url: auth,
            auth_service_api_key: "test-key".to_string(),
        },
    };
    let stdout = Stdout(Arc::new(Mutex::new(Vec::new())));
    let subscriber = tracing_subscriber::fmt()
        .without_time()
        .with_ansi(false)
        .with_writer(stdout.clone())
        .finish();
    let dispatch = tracing::Dispatch::new(subscriber);
    let app = super::relay_router(Arc::new(Relay::new(Some(Arc::new(sink)))))
        .with_state(state)
        .layer(axum::middleware::from_fn(
            move |request: axum::extract::Request, next: axum::middleware::Next| {
                next.run(request).with_subscriber(dispatch.clone())
            },
        ));
    let url = format!("{}/client-telemetry", serve(app).await);
    Harness {
        url,
        spans,
        logs,
        stdout,
        verifications,
    }
}
