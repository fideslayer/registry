use super::persistence_test_support::import_persistence_settings;
use super::*;
use crate::modules::api::service::systems_repository::system_ids_keeping_approvals;

#[tokio::test(flavor = "multi_thread")]
async fn workspace_import_sets_and_clears_stale_approval_choice() {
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
    let root = std::env::temp_dir().join(format!("fides-stale-{}", std::process::id()));
    let state = Arc::new(
        tokio::task::block_in_place(|| {
            AppState::new(import_persistence_settings(
                &root,
                &format!("http://{auth_address}"),
            ))
        })
        .expect("registry state"),
    );
    let mut system_ids = Vec::new();
    for dismiss_stale_approvals in [false, true] {
        let Json(imported) = import_workspace(
            axum::extract::State(Arc::clone(&state)),
            Path("workspace-main".to_string()),
            auth_test_support::auth_headers("caller-token"),
            Json(WorkspaceImport {
                version: semver::Version::new(2, 0, 0),
                systems: vec![WorkspaceExportSystem {
                    name: "Stale approval checkout".to_string(),
                    pr_gate_approval: PrGateApproval::default(),
                    environments: std::collections::BTreeMap::new(),
                    dismiss_stale_approvals,
                    flows: Vec::new(),
                }],
            }),
        )
        .await
        .expect("authorized workspace import");
        system_ids.push(imported.systems[0].id.clone());
        let kept = system_ids_keeping_approvals(&state).expect("load kept approvals");
        assert_eq!(kept.contains(&system_ids[0]), !dismiss_stale_approvals);
    }
    assert_eq!(system_ids[0], system_ids[1]);
    auth_server.abort();
    std::thread::spawn(move || drop(state))
        .join()
        .expect("app state dropped outside Tokio runtime");
}
