use super::*;

use axum::{extract::Path, routing::get, Json, Router};
use std::sync::Arc;

#[tokio::test(flavor = "multi_thread")]
async fn workspace_import_authorizes_and_persists_system_flows_and_environments() {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("auth listener");
    let auth_address = listener.local_addr().expect("auth address");
    let auth_server = tokio::spawn(async move {
        axum::serve(
            listener,
            Router::new().route(
                "/v1/workspaces/workspace-main",
                get(|| async { Json(serde_json::json!({"id": "workspace-main"})) }),
            ),
        )
        .await
        .expect("auth service");
    });
    let root = std::env::temp_dir().join(format!(
        "fideslayer-workspace-import-{}",
        std::process::id()
    ));
    let state = Arc::new(
        tokio::task::block_in_place(|| {
            AppState::new(Settings {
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
                    auth_service_url: format!("http://{auth_address}"),
                    auth_service_api_key: "registry-secret".to_string(),
                },
                cors_allowed_origins: Vec::new(),
            })
        })
        .expect("registry state"),
    );

    let Json(imported) = import_workspace(
        axum::extract::State(Arc::clone(&state)),
        Path("workspace-main".to_string()),
        auth_test_support::auth_headers("caller-token"),
        Json(WorkspaceImport {
            version: 2,
            workspace_id: "source-workspace".to_string(),
            systems: vec![WorkspaceExportSystem {
                id: "source-system".to_string(),
                name: "Checkout".to_string(),
                flows: vec![Flow {
                    id: "source-flow".to_string(),
                    system_id: Some("source-system".to_string()),
                    name: "Checkout flow".to_string(),
                    skill: "Complete checkout.".to_string(),
                    created_at: "2026-01-02T00:00:00Z".to_string(),
                }],
                environments: vec![DeploymentEnvironment {
                    reference: EnvironmentRef::parse(
                        "00000000-0000-0000-0000-000000000010",
                        "staging",
                    )
                    .expect("staging environment reference"),
                    system_name: Some("Checkout".to_string()),
                    prompt: "Use staging checkout.".to_string(),
                }],
            }],
        }),
    )
    .await
    .expect("authorized workspace import");

    assert_eq!(imported.workspace_id, "workspace-main");
    assert_eq!(imported.systems.len(), 1);
    assert_eq!(imported.systems[0].workspace_id, "workspace-main");
    assert_ne!(imported.systems[0].id, "source-system");
    let flows = state.with_db(load_flows_for_test).expect("load flows");
    assert_eq!(flows.len(), 1);
    assert_eq!(
        flows[0].system_id.as_deref(),
        Some(imported.systems[0].id.as_str())
    );
    let environments = state
        .with_db(load_environment_settings_for_test)
        .expect("load environments");
    assert!(environments.environments.iter().any(|environment| {
        environment.reference.key().as_str() == "staging"
            && environment.reference.system_id() == imported.systems[0].id
    }));

    auth_server.abort();
    std::thread::spawn(move || drop(state))
        .join()
        .expect("app state dropped outside Tokio runtime");
}
