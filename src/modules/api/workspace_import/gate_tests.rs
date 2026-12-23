use super::persistence_test_support::import_persistence_settings;
use super::*;

#[tokio::test(flavor = "multi_thread")]
async fn workspace_import_rejects_human_review_until_reviewer_identity() {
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
    let root = std::env::temp_dir().join(format!("fides-import-gate-{}", std::process::id()));
    let state = Arc::new(
        tokio::task::block_in_place(|| {
            AppState::new(import_persistence_settings(
                &root,
                &format!("http://{auth_address}"),
            ))
        })
        .expect("registry state"),
    );
    let result = import_workspace(
        axum::extract::State(Arc::clone(&state)),
        Path("workspace-main".to_string()),
        auth_test_support::auth_headers("caller-token"),
        Json(WorkspaceImport {
            version: semver::Version::new(2, 0, 0),
            shared_environments: std::collections::BTreeMap::default(),
            systems: vec![WorkspaceExportSystem {
                name: "Gated".to_string(),
                pr_gate_approval: PrGateApproval::HumanReview,
                dismiss_stale_approvals: true,
                flows: Vec::new(),
                environments: std::collections::BTreeMap::new(),
            }],
        }),
    )
    .await;
    assert!(
        matches!(result, Err(ApiError::UnprocessableEntity(_))),
        "{:?}",
        result.err()
    );
    auth_server.abort();
    std::thread::spawn(move || drop(state))
        .join()
        .expect("state dropped");
}
