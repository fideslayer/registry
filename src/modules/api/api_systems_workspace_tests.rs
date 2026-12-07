use super::*;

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
        web_app_url: None,
    };
    let state = Arc::new(tokio::task::block_in_place(|| AppState::new(settings)).expect("state"));

    let error = create_system(
        axum::extract::State(Arc::clone(&state)),
        auth_test_support::auth_headers("creator-token"),
        axum::Json(CreateSystemRequest {
            name: "Google".to_string(),
            workspace_id: "workspace-main".to_string(),
            approval_scope: None,
        }),
    )
    .await
    .expect_err("unavailable workspace must be rejected before persistence");

    assert!(matches!(error, ApiError::Forbidden));
    assert!(workspace_checked.load(Ordering::SeqCst));
    let mut db = state.lock_db().expect("db");
    assert!(tokio::task::block_in_place(|| {
        db.query_opt("SELECT id FROM systems WHERE name = 'Google'", &[])
    })
    .expect("systems query")
    .is_none());
    drop(db);
    server.abort();
    std::thread::spawn(move || drop(state))
        .join()
        .expect("app state dropped outside Tokio runtime");
}
