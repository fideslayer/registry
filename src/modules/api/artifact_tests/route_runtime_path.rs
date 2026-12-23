use super::artifact_auth_support::{get_artifact, start_auth_mock};
use super::*;
use crate::modules::api::service_tests::auth_test_support::auth_headers;

#[tokio::test(flavor = "multi_thread")]
async fn artifact_route_serves_recorded_runtime_path_when_api_root_misses() {
    let root = std::env::temp_dir().join(format!("fideslayer-api-root-{}", std::process::id()));
    let api_artifacts = root.join("api-artifacts");
    let runtime_artifact = artifact_fixture("route");
    std::fs::create_dir_all(runtime_artifact.parent().expect("artifact parent"))
        .expect("artifact parent created");
    std::fs::write(&runtime_artifact, b"png").expect("artifact fixture written");
    let auth = start_auth_mock().await;
    let mut settings = test_settings(api_artifacts);
    settings.user_management = auth.settings();
    let state = tokio::task::block_in_place(|| AppState::new(settings)).expect("app state created");
    let mut stored = stored_run_for_test();
    stored.manager_last_result = Some(manager_artifact_snapshot(
        runtime_artifact.to_string_lossy().as_ref(),
    ));
    let system = System {
        id: "00000000-0000-0000-0000-000000000001".to_string(),
        name: "Alpha".to_string(),
        workspace_id: "ws-1".to_string(),
        pr_gate_approval: PrGateApproval::default(),
        approval_scope: ApprovalScope::default(),
        pr_gate_enforcement: true,
    };
    save_system_for_test(&state, &system).expect("system saved");
    state
        .with_db(|db| {
            save_flow_for_test(db, &flow_for_test())?;
            save_run_for_test(db, &stored)
        })
        .expect("run saved");

    let state = std::sync::Arc::new(state);
    let response = get_artifact(
        &state,
        "fideslayer-run-1/screenshots/home-dashboard.png",
        auth_headers("member-ws-1"),
    )
    .await
    .expect("artifact served");

    assert_eq!(response.status(), axum::http::StatusCode::OK);
    assert_eq!(
        response.headers().get(axum::http::header::CONTENT_TYPE),
        Some(&axum::http::HeaderValue::from_static("image/png"))
    );
    std::thread::spawn(move || drop(state))
        .join()
        .expect("app state dropped outside Tokio runtime");
    std::fs::remove_file(runtime_artifact).expect("artifact fixture removed");
    std::fs::remove_dir_all(root).expect("test root removed");
}
