use super::seed::{run_ids, seed_visibility_fixture};
use super::{spawn_authorize_only_auth_service, AppState, Settings, UserManagementSettings};
use super::{test_database_url, ALLOWED_SYSTEM, DENIED_SYSTEM};
use std::sync::Arc;

/// Verifies `GET /api/v1/runs` filtering through the real controller, database, and a
/// mocked Auth Service: filters narrow the visible set, unmatched filters return an empty
/// set, orphaned runs stay excluded, and a filter matching an unauthorized System never
/// surfaces its runs.
#[tokio::test(flavor = "multi_thread")]
async fn list_runs_applies_filters_without_bypassing_authorization() {
    let (address, server) = spawn_authorize_only_auth_service().await;
    let root = std::env::temp_dir().join(format!(
        "fideslayer-list-runs-filters-{}",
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
    let state = Arc::new(AppState::new(settings).expect("state"));
    seed_visibility_fixture(&state);
    state
        .with_db(|db| {
            let data: String = db
                .query_one("SELECT data FROM runs WHERE id = 'run-orphan'", &[])?
                .get(0);
            let orphan: serde_json::Value = serde_json::from_str(&data)?;
            assert_eq!(
                orphan["flow_id"], "flow-missing",
                "fixture must retain the orphaned payload"
            );
            Ok(())
        })
        .expect("orphan fixture readback");

    assert_eq!(run_ids(&state, None, None).await, vec!["run-checkout"]);
    assert_eq!(
        run_ids(&state, Some(ALLOWED_SYSTEM), Some("flow-checkout")).await,
        vec!["run-checkout"]
    );
    assert_eq!(
        run_ids(&state, Some(DENIED_SYSTEM), Some("flow-billing"))
            .await
            .len(),
        0
    );
    assert_eq!(run_ids(&state, None, Some("flow-missing")).await.len(), 0);
    assert_eq!(
        run_ids(&state, Some(ALLOWED_SYSTEM), Some("flow-billing"))
            .await
            .len(),
        0
    );

    server.abort();
}
