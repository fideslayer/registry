include!("create_system_idempotency_test_settings.rs");

#[tokio::test(flavor = "multi_thread")]
async fn create_system_returns_existing_system_without_recreating_product_data() {
    use axum::{
        http::HeaderMap,
        routing::{get, post},
        Json, Router,
    };
    use std::sync::Arc;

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
                )
        )
        .await
        .expect("auth service");
    });
    let root =
        std::env::temp_dir().join(format!("fideslayer-existing-system-{}", std::process::id()));
    let settings = existing_system_test_settings(root.join("artifacts"), format!("http://{address}"));
    let state = Arc::new(tokio::task::block_in_place(|| AppState::new(settings)).expect("state"));
    let request = CreateSystemRequest {
        name: "Google".to_string(),
        workspace_id: "workspace-main".to_string(),
        approval_scope: None,
    };

    let _created = create_system(
        axum::extract::State(Arc::clone(&state)),
        auth_test_support::auth_headers("creator-token"),
        axum::Json(request),
    )
    .await
    .expect("initial system creation");
    let existing = create_system(
        axum::extract::State(Arc::clone(&state)),
        auth_test_support::auth_headers("creator-token"),
        axum::Json(CreateSystemRequest {
            name: "Google".to_string(),
            workspace_id: "workspace-main".to_string(),
            approval_scope: None,
        }),
    )
    .await
    .expect("existing system response")
    .0;

    let other_workspace = create_system(
        axum::extract::State(Arc::clone(&state)),
        auth_test_support::auth_headers("creator-token"),
        axum::Json(CreateSystemRequest {
            name: "Google".to_string(),
            workspace_id: "workspace-secondary".to_string(),
            approval_scope: None,
        }),
    )
    .await
    .expect("same display name in another workspace")
    .0;

    uuid::Uuid::parse_str(&existing.id).expect("existing system UUID");
    uuid::Uuid::parse_str(&other_workspace.id).expect("other workspace UUID");
    assert_ne!(existing.id, other_workspace.id);

    server.abort();
    std::thread::spawn(move || drop(state))
        .join()
        .expect("app state dropped outside Tokio runtime");
}
