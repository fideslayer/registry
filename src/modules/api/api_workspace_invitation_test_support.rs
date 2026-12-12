use std::{
    net::SocketAddr,
    sync::{Arc, Mutex},
};

use axum::{
    body::{to_bytes, Bytes},
    extract::Request,
    http::{HeaderMap, StatusCode},
    response::IntoResponse,
    routing::{delete, get},
    Json, Router,
};
use tokio::task::JoinHandle;

/// A request the mock Auth Service received: method, path, headers and body.
pub(super) type ForwardedRequest = (reqwest::Method, String, HeaderMap, Bytes);

/// Starts a mock Auth Service that records every invitation request it receives.
pub(super) async fn spawn_invitation_auth_service() -> (
    SocketAddr,
    Arc<Mutex<Vec<ForwardedRequest>>>,
    JoinHandle<()>,
) {
    let requests = Arc::new(Mutex::new(Vec::new()));
    let recorded_requests = Arc::clone(&requests);
    let invitation_handler = move |request: Request| {
        let recorded_requests = Arc::clone(&recorded_requests);
        async move {
            let (parts, body) = request.into_parts();
            let body = to_bytes(body, usize::MAX).await.expect("request body");
            recorded_requests.lock().expect("requests lock").push((
                parts.method.clone(),
                parts.uri.path().to_string(),
                parts.headers,
                body,
            ));
            match parts.method {
                reqwest::Method::GET => Json(serde_json::json!([])).into_response(),
                reqwest::Method::POST => (
                    StatusCode::CREATED,
                    Json(serde_json::json!({"id": "invite-1"})),
                )
                    .into_response(),
                reqwest::Method::DELETE => StatusCode::NOT_FOUND.into_response(),
                _ => StatusCode::METHOD_NOT_ALLOWED.into_response(),
            }
        }
    };
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("auth listener");
    let address = listener.local_addr().expect("auth address");
    let server = tokio::spawn(async move {
        axum::serve(
            listener,
            Router::new()
                .route(
                    "/v1/workspaces/{workspace_id}/invitations",
                    get(invitation_handler.clone()).post(invitation_handler.clone()),
                )
                .route(
                    "/v1/workspaces/{workspace_id}/invitations/{invitation_id}",
                    delete(invitation_handler),
                ),
        )
        .await
        .expect("auth service");
    });
    (address, requests, server)
}
