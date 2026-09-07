use super::*;

#[test]
fn recorded_artifact_file_requires_exact_recorded_url() {
    let mut stored = stored_run_for_test();
    stored.manager_last_result = Some(manager_artifact_snapshot("/tmp/secret.png"));

    let resolved = recorded_artifact_file(&[stored], "fideslayer-run-1/screenshots/other.png");

    assert!(resolved.is_none());
}
