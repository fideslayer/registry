use super::*;

#[tokio::test(flavor = "multi_thread")]
#[expect(
    clippy::items_after_statements,
    reason = "test-local mock handler keeps its request-capture state in the enclosing test"
)]
#[expect(
    clippy::too_many_lines,
    reason = "test-local mock server and assertions are intentionally co-located"
)]
async fn create_system_persists_product_data_then_grants_creator_owner_through_auth_service() {
    use axum::{
        http::HeaderMap,
        routing::{get, post},
        Json, Router,
    };
    use std::sync::{Arc, Mutex};

    let owner_grant = Arc::new(Mutex::new(None));
    let recorded_grant = Arc::clone(&owner_grant);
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
                .route(
                    "/v1/resources/owner",
                    post(
                        move |headers: HeaderMap, Json(body): Json<serde_json::Value>| {
                            let recorded_grant = Arc::clone(&recorded_grant);
                            async move {
                                assert_eq!(
                                    headers
                                        .get("authorization")
                                        .and_then(|value| value.to_str().ok()),
                                    Some("Bearer creator-token")
                                );
                                *recorded_grant.lock().expect("grant lock") = Some(body);
                                Json(serde_json::json!({"created": true}))
                            }
                        },
                    ),
                ),
        )
        .await
        .expect("auth service");
    });
    let root = std::env::temp_dir().join(format!("fideslayer-systems-{}", std::process::id()));
    let settings = Settings {
        bind_addr: "127.0.0.1:0".to_string(),
        database_url: test_database_url(),
        artifacts_dir: root.join("artifacts"),
        manager_base_url: "http://127.0.0.1:5790".to_string(),
        api_base_url: "http://127.0.0.1:8787".to_string(),
        langsmith_api_key: None,
        langsmith_api_url: "https://api.smith.langchain.com/api/v1".to_string(),
        mcp_readonly_tools_enabled: true,
        mcp_mutating_tools_enabled: false,
        mcp_require_auth: false,
        mcp_api_key: None,
        mcp_gateway_context_secret: None,
        user_management: UserManagementSettings {
            auth_service_url: format!("http://{address}"),
            auth_service_api_key: "registry-secret".to_string(),
        },
        cors_allowed_origins: Vec::new(),
    };
    let state = Arc::new(tokio::task::block_in_place(|| AppState::new(settings)).expect("state"));
    let system = create_system(
        axum::extract::State(Arc::clone(&state)),
        auth_test_support::auth_headers("creator-token"),
        axum::Json(CreateSystemRequest {
            name: "Google".to_string(),
            workspace_id: "workspace-main".to_string(),
        }),
    )
    .await
    .expect("system created")
    .0;

    let system_id = uuid::Uuid::parse_str(&system.id).expect("generated system UUID");
    assert_eq!(system.name, "Google");
    assert_eq!(
        *owner_grant.lock().expect("grant lock"),
        Some(serde_json::json!({
            "resource_type":"system", "resource_id":system.id, "workspace_id":"workspace-main"
        }))
    );
    assert_eq!(
        state
            .with_db(|db| {
                Ok(db
                    .query_one(
                        "SELECT workspace_id FROM systems WHERE id = $1",
                        &[&system_id],
                    )?
                    .try_get::<_, String>(0)?)
            })
            .expect("stored system workspace"),
        "workspace-main"
    );
    assert_eq!(
        state
            .with_db(|db| {
                Ok(db
                    .query_one("SELECT name FROM systems WHERE id = $1", &[&system_id])?
                    .try_get::<_, String>(0)?)
            })
            .expect("stored system name"),
        "Google"
    );
    server.abort();
    std::thread::spawn(move || drop(state))
        .join()
        .expect("app state dropped outside Tokio runtime");
}

#[tokio::test(flavor = "multi_thread")]
#[expect(
    clippy::items_after_statements,
    clippy::too_many_lines,
    reason = "test-local mock handler keeps its request-capture state in the enclosing test"
)]
async fn create_system_does_not_replay_owner_grant_for_an_existing_system() {
    use axum::{
        http::{HeaderMap, StatusCode},
        routing::{get, post},
        Json, Router,
    };
    use std::sync::{Arc, Mutex};

    let owner_grant_calls = Arc::new(Mutex::<u8>::new(0));
    let recorded_owner_grant_calls = Arc::clone(&owner_grant_calls);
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
                .route(
                    "/v1/resources/owner",
                    post(move || {
                        let recorded_owner_grant_calls = Arc::clone(&recorded_owner_grant_calls);
                        async move {
                            *recorded_owner_grant_calls.lock().expect("grant calls lock") += 1;
                            StatusCode::OK
                        }
                    }),
                ),
        )
        .await
        .expect("auth service");
    });
    let root =
        std::env::temp_dir().join(format!("fideslayer-existing-system-{}", std::process::id()));
    let settings = Settings {
        bind_addr: "127.0.0.1:0".to_string(),
        database_url: test_database_url(),
        artifacts_dir: root.join("artifacts"),
        manager_base_url: "http://127.0.0.1:5790".to_string(),
        api_base_url: "http://127.0.0.1:8787".to_string(),
        langsmith_api_key: None,
        langsmith_api_url: "https://api.smith.langchain.com/api/v1".to_string(),
        mcp_readonly_tools_enabled: true,
        mcp_mutating_tools_enabled: false,
        mcp_require_auth: false,
        mcp_api_key: None,
        mcp_gateway_context_secret: None,
        user_management: UserManagementSettings {
            auth_service_url: format!("http://{address}"),
            auth_service_api_key: "registry-secret".to_string(),
        },
        cors_allowed_origins: Vec::new(),
    };
    let state = Arc::new(tokio::task::block_in_place(|| AppState::new(settings)).expect("state"));
    let request = CreateSystemRequest {
        name: "Google".to_string(),
        workspace_id: "workspace-main".to_string(),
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
        }),
    )
    .await
    .expect("same display name in another workspace")
    .0;

    uuid::Uuid::parse_str(&existing.id).expect("existing system UUID");
    uuid::Uuid::parse_str(&other_workspace.id).expect("other workspace UUID");
    assert_ne!(existing.id, other_workspace.id);
    assert_eq!(*owner_grant_calls.lock().expect("grant calls lock"), 2);
    server.abort();
    std::thread::spawn(move || drop(state))
        .join()
        .expect("app state dropped outside Tokio runtime");
}
