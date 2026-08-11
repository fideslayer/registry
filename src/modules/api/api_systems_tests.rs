use super::*;

#[test]
fn migrations_create_a_persistent_systems_table() {
    let mut db = test_database();
    run_migrations_for_test(&mut db).expect("schema migration");

    db.execute(
        "INSERT INTO systems (id, name, created_at) VALUES ($1, $2, $3)",
        &[&"marketing", &"Marketing", &"2026-08-08T00:00:00Z"],
    )
    .expect("systems table accepts persisted System records");
}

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

    assert_eq!(system.id, "google");
    assert_eq!(system.name, "Google");
    assert_eq!(
        *owner_grant.lock().expect("grant lock"),
        Some(serde_json::json!({
            "resource_type":"system", "resource_id":"google", "workspace_id":"workspace-main"
        }))
    );
    let mut db = state.lock_db().expect("db");
    assert_eq!(
        tokio::task::block_in_place(
            || db.query_one("SELECT workspace_id FROM systems WHERE id = 'google'", &[])
        )
        .expect("stored system workspace")
        .try_get::<_, String>(0)
        .expect("stored workspace id"),
        "workspace-main"
    );
    assert_eq!(
        tokio::task::block_in_place(
            || db.query_one("SELECT name FROM systems WHERE id = 'google'", &[])
        )
        .expect("stored system")
        .try_get::<_, String>(0)
        .expect("stored system name"),
        "Google"
    );
    drop(db);
    server.abort();
    std::thread::spawn(move || drop(state))
        .join()
        .expect("app state dropped outside Tokio runtime");
}

#[tokio::test(flavor = "multi_thread")]
async fn create_system_checks_the_supplied_workspace_with_auth_service_before_persisting() {
    use axum::{http::StatusCode, routing::get, Router};
    use std::sync::{
        atomic::{AtomicBool, Ordering},
        Arc,
    };

    let workspace_checked = Arc::new(AtomicBool::new(false));
    let recorded_check = Arc::clone(&workspace_checked);
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("listener");
    let address = listener.local_addr().expect("address");
    let server = tokio::spawn(async move {
        axum::serve(
            listener,
            Router::new().route(
                "/v1/workspaces/workspace-main",
                get(move || {
                    let recorded_check = Arc::clone(&recorded_check);
                    async move {
                        recorded_check.store(true, Ordering::SeqCst);
                        StatusCode::FORBIDDEN
                    }
                }),
            ),
        )
        .await
        .expect("auth service");
    });
    let root = std::env::temp_dir().join(format!(
        "fideslayer-system-create-denied-{}",
        std::process::id()
    ));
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

    let error = create_system(
        axum::extract::State(Arc::clone(&state)),
        auth_test_support::auth_headers("creator-token"),
        axum::Json(CreateSystemRequest {
            name: "Google".to_string(),
            workspace_id: "workspace-main".to_string(),
        }),
    )
    .await
    .expect_err("unavailable workspace must be rejected before persistence");

    assert!(matches!(error, ApiError::Forbidden));
    assert!(workspace_checked.load(Ordering::SeqCst));
    let mut db = state.lock_db().expect("db");
    assert!(tokio::task::block_in_place(|| {
        db.query_opt("SELECT id FROM systems WHERE id = 'google'", &[])
    })
    .expect("systems query")
    .is_none());
    drop(db);
    server.abort();
    std::thread::spawn(move || drop(state))
        .join()
        .expect("app state dropped outside Tokio runtime");
}

#[tokio::test(flavor = "multi_thread")]
#[expect(
    clippy::items_after_statements,
    reason = "test-local mock handler keeps its request-capture state in the enclosing test"
)]
async fn system_view_delegates_to_auth_service_with_persisted_workspace() {
    use axum::{
        http::HeaderMap,
        routing::{get, post},
        Json, Router,
    };
    use std::sync::{Arc, Mutex};

    let authorization_request = Arc::new(Mutex::new(None));
    let captured_request = Arc::clone(&authorization_request);
    async fn verify(_: HeaderMap) -> Json<serde_json::Value> {
        Json(
            serde_json::json!({"user_id":"internal-ofek","auth0_sub":"auth0|ofek","email":null,"email_verified":true,"workspace_ids":["workspace-main"]}),
        )
    }
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("listener");
    let address = listener.local_addr().expect("address");
    let server = tokio::spawn(async move {
        axum::serve(listener, Router::new()
     .route("/v1/verify", post(verify))
     .route(
         "/v1/workspaces/workspace-main",
         get(|| async { Json(serde_json::json!({"id":"workspace-main"})) }),
     )
     .route("/v1/authorize", post(move |Json(body): Json<serde_json::Value>| {
                let captured_request = Arc::clone(&captured_request);
                async move {
                    *captured_request.lock().expect("request lock") = Some(body);
                    Json(serde_json::json!({"allow":true,"policy_id":"fideslayer.abac.v1","reason_code":"policy_allowed"}))
                }
            })))
        .await.expect("auth service");
    });
    let root = std::env::temp_dir().join(format!("fideslayer-system-view-{}", std::process::id()));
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
    {
        let mut db = state.lock_db().expect("db");
        tokio::task::block_in_place(|| db.execute(
            "INSERT INTO systems (id, name, workspace_id, created_at) VALUES ('google', 'Google', 'workspace-main', '2026-08-09T00:00:00Z')", &[]
        )).expect("system");
    }

    assert!(can_view_system(
        &state,
        &auth_test_support::auth_headers("viewer-token"),
        "google"
    )
    .await
    .expect("auth decision"));
    assert_eq!(
        *authorization_request.lock().expect("request lock"),
        Some(serde_json::json!({
            "action":"view", "resource":{"resource_type":"system","resource_id":"google","workspace_id":"workspace-main"}, "context":{"mfa_required":false}
        }))
    );
    server.abort();
    std::thread::spawn(move || drop(state))
        .join()
        .expect("app state dropped outside Tokio runtime");
}

#[tokio::test(flavor = "multi_thread")]
async fn list_systems_returns_only_persisted_systems_allowed_by_auth_service() {
    use axum::{routing::post, Json, Router};
    use std::sync::Arc;

    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("listener");
    let address = listener.local_addr().expect("address");
    let server = tokio::spawn(async move {
        axum::serve(
            listener,
            Router::new().route(
                "/v1/authorize",
                post(|Json(body): Json<serde_json::Value>| async move {
                    let resource_id = body["resource"]["resource_id"].as_str();
                    Json(serde_json::json!({"allow": resource_id == Some("allowed")}))
                }),
            ),
        )
        .await
        .expect("auth service");
    });
    let root = std::env::temp_dir().join(format!("fideslayer-list-systems-{}", std::process::id()));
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
    let state = Arc::new(AppState::new(settings).expect("state"));
    {
        let mut db = state.lock_db().expect("db");
        tokio::task::block_in_place(|| {
            db.execute(
                "INSERT INTO systems (id, name, workspace_id, created_at) VALUES
                 ($1, $2, $3, $4), ($5, $6, $7, $8)",
                &[
                    &"allowed",
                    &"Allowed",
                    &"workspace-main",
                    &"2026-08-10T00:00:00Z",
                    &"denied",
                    &"Denied",
                    &"workspace-main",
                    &"2026-08-10T00:00:00Z",
                ],
            )
        })
        .expect("systems");
    }

    let systems = list_systems(
        axum::extract::State(state),
        axum::extract::Query(ListSystemsQuery { workspace_id: None }),
        auth_test_support::auth_headers("viewer-token"),
    )
    .await
    .expect("authorized systems")
    .0;

    assert_eq!(systems.len(), 1);
    assert_eq!(systems[0].id, "allowed");
    assert_eq!(systems[0].name, "Allowed");
    server.abort();
}
