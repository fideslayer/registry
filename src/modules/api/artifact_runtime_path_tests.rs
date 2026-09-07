use super::*;

#[test]
fn recorded_artifact_file_uses_runtime_path_when_api_root_differs() {
    let mut stored = stored_run_for_test();
    let artifact_path = artifact_fixture("home");
    std::fs::write(&artifact_path, b"png").expect("artifact fixture written");
    stored.manager_last_result = Some(manager_artifact_snapshot(
        artifact_path.to_string_lossy().as_ref(),
    ));

    let resolved =
        recorded_artifact_file(&[stored], "fideslayer-run-1/screenshots/home-dashboard.png");

    assert_eq!(resolved.as_deref(), Some(artifact_path.as_path()));
    std::fs::remove_file(artifact_path).expect("artifact fixture removed");
}
