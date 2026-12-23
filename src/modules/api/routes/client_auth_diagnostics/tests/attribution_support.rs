use crate::modules::api::service::{DiagnosticAuthState, UserManagementSettings};
use axum::{
    http::{HeaderMap, StatusCode},
    routing::post,
    Json, Router,
};
use std::sync::{Arc, Mutex};
use tracing::instrument::WithSubscriber;

#[derive(Clone, Default)]
pub(super) struct Logs(pub(super) Arc<Mutex<Vec<u8>>>);
impl<'writer> tracing_subscriber::fmt::MakeWriter<'writer> for Logs {
    type Writer = tracing_subscriber::fmt::writer::MutexGuardWriter<'writer, Vec<u8>>;
    fn make_writer(&'writer self) -> Self::Writer {
        self.0.make_writer()
    }
    fn make_writer_for(&'writer self, _meta: &tracing::Metadata<'_>) -> Self::Writer {
        self.make_writer()
    }
}

pub(super) async fn start() -> (String, Logs, Vec<tokio::task::JoinHandle<()>>) {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("auth listener");
    let auth_address = listener.local_addr().expect("auth address");
    let auth = tokio::spawn(async move {
        axum::serve(listener, Router::new().route("/v1/verify", post(verify)))
            .await
            .expect("auth server");
    });
    let state = DiagnosticAuthState {
        client: reqwest::Client::new(),
        settings: UserManagementSettings {
            auth_service_url: format!("http://{auth_address}"),
            auth_service_api_key: "test-key".to_string(),
        },
    };
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("diagnostic listener");
    let address = listener.local_addr().expect("diagnostic address");
    let logs = Logs::default();
    let writer = logs.clone();
    let subscriber = tracing_subscriber::fmt()
        .without_time()
        .with_ansi(false)
        .with_writer(writer)
        .finish();
    let dispatch = tracing::Dispatch::new(subscriber);
    let app = super::authenticated_router()
        .with_state(state)
        .layer(axum::middleware::from_fn(
            move |request: axum::extract::Request, next: axum::middleware::Next| {
                next.run(request).with_subscriber(dispatch.clone())
            },
        ));
    let server = tokio::spawn(async move {
        axum::serve(listener, app).await.expect("diagnostic server");
    });
    (
        format!("http://{address}/client-auth/diagnostics/attributed"),
        logs,
        vec![auth, server],
    )
}

async fn verify(headers: HeaderMap) -> Result<Json<serde_json::Value>, StatusCode> {
    if headers
        .get("authorization")
        .and_then(|value| value.to_str().ok())
        != Some("Bearer test-token")
        || headers
            .get("x-auth-service-key")
            .and_then(|value| value.to_str().ok())
            != Some("test-key")
    {
        return Err(StatusCode::UNAUTHORIZED);
    }
    Ok(Json(serde_json::json!({
        "user_id": "trusted-internal-user", "auth0_sub": "auth0|private-subject",
        "email": "private@example.test", "email_verified": true, "workspace_ids": []
    })))
}
