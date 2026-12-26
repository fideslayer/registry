use std::sync::{atomic::AtomicUsize, Arc};

use axum::{http::StatusCode, Router};
use opentelemetry_sdk::{logs::InMemoryLogExporter, trace::SpanData};
use serde_json::Value;

use super::support::{Capture, Stdout};

/// One running relay with its captured output.
pub(super) struct Harness {
    /// Relay endpoint.
    pub(super) url: String,
    /// Forwarded spans.
    pub(super) spans: Capture,
    /// Forwarded log records.
    pub(super) logs: InMemoryLogExporter,
    /// Registry stdout.
    pub(super) stdout: Stdout,
    /// Auth Service calls.
    pub(super) verifications: Arc<AtomicUsize>,
}

/// Serves a router on a free local port.
pub(super) async fn serve(app: Router) -> String {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("listener");
    let address = listener.local_addr().expect("address");
    tokio::spawn(async move { axum::serve(listener, app).await.expect("server") });
    format!("http://{address}")
}

impl Harness {
    /// Posts a body with a bearer token.
    pub(super) async fn post(&self, token: &str, body: &Value) -> StatusCode {
        reqwest::Client::new()
            .post(&self.url)
            .bearer_auth(token)
            .json(body)
            .send()
            .await
            .expect("response")
            .status()
    }

    /// The forwarded spans.
    pub(super) fn exported(&self) -> Vec<SpanData> {
        self.spans.spans()
    }
}
