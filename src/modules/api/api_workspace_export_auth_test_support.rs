/// Spins up a stub Auth Service that only authorizes access to `system_id` `...0001`.
async fn spawn_workspace_export_auth_server() -> (tokio::task::JoinHandle<()>, std::net::SocketAddr)
{
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("auth listener");
    let auth_address = listener.local_addr().expect("auth address");
    let auth_server = tokio::spawn(async move {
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
    (auth_server, auth_address)
}
