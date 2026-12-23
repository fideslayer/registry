use axum::{
    Json, Router,
    http::HeaderMap,
    routing::{get, post},
};

/// Starts the authorization-service fixture for System persistence verification.
pub(super) async fn spawn() -> (std::net::SocketAddr, tokio::task::JoinHandle<()>) {
    async fn verify(_: HeaderMap) -> Json<serde_json::Value> {
        Json(serde_json::json!({
            "user_id": "internal-ofek", "auth0_sub": "auth0|ofek", "email": null,
            "email_verified": true, "workspace_ids": []
        }))
    }
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("listener");
    let address = listener.local_addr().expect("address");
    let server = tokio::spawn(async move {
        axum::serve(
            listener,
            Router::new()
                .route("/v1/verify", post(verify))
                .route(
                    "/v1/workspaces/workspace-main",
                    get(|| async { Json(serde_json::json!({"id":"workspace-main"})) }),
                )
                .route(
                    "/v1/workspaces/workspace-secondary",
                    get(|| async { Json(serde_json::json!({"id":"workspace-secondary"})) }),
                ),
        )
        .await
        .expect("auth service");
    });
    (address, server)
}
