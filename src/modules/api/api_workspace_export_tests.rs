use super::*;
use axum::{extract::Path, Json};
use std::sync::Arc;

#[path = "workspace_export_authorization_server.rs"]
mod authorization_server;
#[path = "workspace_export_response_contract.rs"]
mod response_contract;

include!("api_workspace_export_test_support.rs");
include!("api_workspace_export_assertions_tests.rs");
#[tokio::test(flavor = "multi_thread")]
async fn workspace_export_authorizes_workspace_and_nests_owned_flows_and_environments() {
    let (auth_address, auth_server) =
        authorization_server::start_workspace_export_authorization_server().await;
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
    response_contract::assert_workspace_export_response_contract(
        &serde_json::to_value(export).expect("export JSON"),
    );

    auth_server.abort();
    std::thread::spawn(move || drop(state))
        .join()
        .expect("app state dropped outside Tokio runtime");
}
