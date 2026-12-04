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
                    Json(serde_json::json!({"allow": resource_id == Some("00000000-0000-0000-0000-000000000002")}))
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
        web_app_url: None,
    };
    let state = Arc::new(AppState::new(settings).expect("state"));
    {
        let mut db = state.lock_db().expect("db");
        tokio::task::block_in_place(|| {
            db.execute(
                "INSERT INTO systems (id, name, workspace_id, created_at) VALUES
                 (($1::text)::uuid, $2, $3, $4), (($5::text)::uuid, $6, $7, $8)",
                &[
                    &"00000000-0000-0000-0000-000000000002",
                    &"Allowed",
                    &"workspace-main",
                    &"2026-08-10T00:00:00Z",
                    &"00000000-0000-0000-0000-000000000003",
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
    assert_eq!(systems[0].id, "00000000-0000-0000-0000-000000000002");
    assert_eq!(systems[0].name, "Allowed");
    server.abort();
}
