use super::*;

#[test]
fn migrations_create_a_persistent_systems_table() {
    let mut db = rusqlite::Connection::open_in_memory().expect("in-memory db");
    run_migrations_for_test(&mut db).expect("schema migration");

    db.execute(
        "INSERT INTO systems (id, name, created_at) VALUES (?1, ?2, ?3)",
        rusqlite::params!["marketing", "Marketing", "2026-08-08T00:00:00Z"],
    )
    .expect("systems table accepts persisted System records");
}

#[tokio::test]
async fn create_system_persists_product_data_then_grants_creator_owner_through_auth_service() {
    use axum::{http::HeaderMap, routing::post, Json, Router};
    use std::{
        path::PathBuf,
        sync::{Arc, Mutex},
    };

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
            Router::new().route("/v1/verify", post(verify)).route(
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
        database_path: PathBuf::from(root.join("api.sqlite3")),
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
    let db = state.lock_db().expect("db");
    assert_eq!(
        db.query_row(
            "SELECT workspace_id FROM systems WHERE id = 'google'",
            [],
            |row| row.get::<_, String>(0)
        )
        .expect("stored system workspace"),
        "workspace-main"
    );
    assert_eq!(
        db.query_row("SELECT name FROM systems WHERE id = 'google'", [], |row| {
            row.get::<_, String>(0)
        })
        .expect("stored system"),
        "Google"
    );
    server.abort();
}
