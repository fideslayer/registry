use super::*;
use axum::{
    extract::Path,
    routing::{get, post},
    Json, Router,
};
use std::sync::Arc;

include!("api_workspace_export_test_support.rs");
include!("api_workspace_export_auth_test_support.rs");
include!("api_workspace_export_assertions_tests.rs");
#[tokio::test(flavor = "multi_thread")]
async fn workspace_export_authorizes_workspace_and_nests_owned_flows_and_environments() {
    let (auth_server, auth_address) = spawn_workspace_export_auth_server().await;
    let root = std::env::temp_dir().join(format!(
        "fideslayer-workspace-export-{}",
        std::process::id()
    ));
    let state = Arc::new(
        tokio::task::block_in_place(|| {
            AppState::new(workspace_export_test_settings(
                root.join("artifacts"),
                format!("http://{auth_address}"),
            ))
        })
        .expect("registry state"),
    );
    let system_id = "00000000-0000-0000-0000-000000000001";
    seed_workspace_export_data(&state, system_id);
    state
        .with_db(|db| {
            Ok(db.execute(
                "INSERT INTO shared_environments (workspace_id, environment_key, initial_prompt, created_at) VALUES ('workspace-main', 'staging', 'go test staging', '2026-12-05')",
                &[],
            ))
        })
        .expect("shared row")
        .expect("insert shared row");
    let Json(export) = export_workspace(
        axum::extract::State(Arc::clone(&state)),
        Path("workspace-main".to_string()),
        auth_test_support::auth_headers("caller-token"),
    )
    .await
    .expect("authorized workspace export");

    assert_repeated_export_is_read_only(&state, &serde_json::to_vec(&export).unwrap()).await;
    assert_eq!(
        serde_json::to_value(export).expect("export JSON"),
        serde_json::json!({
            "version": "2.0.0",
            "systems": [{
                "name": "Checkout",
                "flows": [
                    {
                        "name": "Account flow",
                        "instructions": "Create an account."
                    },
                    {
                        "name": "Checkout flow",
                        "instructions": "Complete checkout.",
                        "mermaid_flowchart": "flowchart TD\nStart --> Complete",
                        "tags": ["checkout", "smoke"]
                    }
                ],
                "environments": {
                    "staging": {
                        "prompt": "Use staging checkout."
                    }
                }
            }],
            "shared_environments": {
                "staging": {
                    "prompt": "go test staging"
                }
            }
        }),
    );

    auth_server.abort();
    std::thread::spawn(move || drop(state))
        .join()
        .expect("app state dropped outside Tokio runtime");
}
