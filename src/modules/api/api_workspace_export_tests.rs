use super::*;

use axum::{
    extract::Path,
    routing::{get, post},
    Json, Router,
};
use std::sync::Arc;

#[tokio::test(flavor = "multi_thread")]
async fn workspace_export_authorizes_workspace_and_nests_owned_flows_and_environments() {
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
    let root = std::env::temp_dir().join(format!(
        "fideslayer-workspace-export-{}",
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
    let system_id = "00000000-0000-0000-0000-000000000001";
    state
        .with_db(|db| {
            let system_id = uuid::Uuid::parse_str(system_id).expect("system UUID");
            db.execute(
                "INSERT INTO systems (id, name, workspace_id, created_at) VALUES ($1, $2, $3, $4)",
                &[
                    &system_id,
                    &"Checkout",
                    &"workspace-main",
                    &"2026-01-01T00:00:00Z",
                ],
            )?;
            db.execute(
                "INSERT INTO systems (id, name, workspace_id, created_at) VALUES ($1, $2, $3, $4)",
                &[
                    &uuid::Uuid::parse_str("00000000-0000-0000-0000-000000000002")
                        .expect("hidden system UUID"),
                    &"Hidden",
                    &"workspace-main",
                    &"2026-01-01T00:00:00Z",
                ],
            )?;
            save_flow_for_test(
                db,
                &Flow {
                    id: "flow-checkout".to_string(),
                    system_id: Some(system_id.to_string()),
                    name: "Checkout flow".to_string(),
                    skill: "Complete checkout.".to_string(),
                    created_at: "2026-01-02T00:00:00Z".to_string(),
                },
            )?;
            save_environment_settings_for_test(
                db,
                &EnvironmentSettings {
                    environments: vec![DeploymentEnvironment {
                        reference: EnvironmentRef::parse(system_id, "staging")
                            .expect("staging environment reference"),
                        system_name: Some("Checkout".to_string()),
                        prompt: "Use staging checkout.".to_string(),
                    }],
                },
            )
        })
        .expect("seed export data");

    let Json(export) = export_workspace(
        axum::extract::State(Arc::clone(&state)),
        Path("workspace-main".to_string()),
        auth_test_support::auth_headers("caller-token"),
    )
    .await
    .expect("authorized workspace export");

    assert_eq!(
        serde_json::to_value(export).expect("export JSON"),
        serde_json::json!({
            "version": 2,
            "systems": [{
                "name": "Checkout",
                "flows": [{
                    "name": "Checkout flow",
                    "skill": "Complete checkout."
                }],
                "environments": {
                    "staging": {
                        "prompt": "Use staging checkout."
                    }
                }
            }]
        }),
    );

    auth_server.abort();
    std::thread::spawn(move || drop(state))
        .join()
        .expect("app state dropped outside Tokio runtime");
}
