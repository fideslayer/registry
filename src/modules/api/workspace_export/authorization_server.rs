use axum::{
    routing::{get, post},
    Json, Router,
};

/// Starts an authorization service that permits only the Checkout system export.
pub(super) async fn start_workspace_export_authorization_server(
) -> (std::net::SocketAddr, tokio::task::JoinHandle<()>) {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("auth listener");
    let address = listener.local_addr().expect("auth address");
    let server = tokio::spawn(async move {
        axum::serve(
            listener,
            Router::new()
                .route(
                    "/v1/workspaces/workspace-main",
                    get(|| async { Json(serde_json::json!({"id": "workspace-main"})) }),
                )
                .route(
                    "/v1/authorize",
                    post(|Json(body): Json<serde_json::Value>| async move {
                        Json(serde_json::json!({
                            "allow": body["resource"]["resource_id"]
                                == "00000000-0000-0000-0000-000000000001"
                        }))
                    }),
                ),
        )
        .await
        .expect("auth service");
    });
    (address, server)
}
