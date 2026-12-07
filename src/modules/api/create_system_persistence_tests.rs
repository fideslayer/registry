#[path = "create_system_persistence_auth_server.rs"]
/// Starts the authorization fixture used by this persistence test.
mod auth_server;

#[tokio::test(flavor = "multi_thread")]
async fn create_system_persists_product_data_after_workspace_authorization() {
    use std::sync::Arc;

    let (address, server) = auth_server::spawn().await;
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
        web_app_url: None,
    };
    let state = Arc::new(tokio::task::block_in_place(|| AppState::new(settings)).expect("state"));
    let system = create_system(
        axum::extract::State(Arc::clone(&state)),
        auth_test_support::auth_headers("creator-token"),
        axum::Json(CreateSystemRequest {
            name: "Google".to_string(),
            workspace_id: "workspace-main".to_string(),
            approval_scope: None,
        }),
    )
    .await
    .expect("system created")
    .0;

    let system_id = uuid::Uuid::parse_str(&system.id).expect("generated system UUID");
    assert_eq!(system.name, "Google");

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
