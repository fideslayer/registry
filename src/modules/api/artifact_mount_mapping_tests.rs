use super::*;

#[test]
fn recorded_artifact_file_maps_container_artifacts_mount_to_project_data() {
    let mut stored = stored_run_for_test();
    let relative = format!(
        "fideslayer-artifact-serving-{}/screenshots/mounted-home.png",
        std::process::id()
    );
    let project_path = PathBuf::from("data/artifacts").join(&relative);
    std::fs::create_dir_all(project_path.parent().expect("artifact parent"))
        .expect("artifact parent created");
    std::fs::write(&project_path, b"png").expect("artifact fixture written");
    stored.manager_last_result = Some(serde_json::json!({
        "container": { "artifacts": [{
            "kind": "screenshot", "name": "mounted-home",
            "path": format!("/artifacts/{relative}"),
            "url": format!("/artifacts/{relative}")
        }]}
    }));

    let resolved = recorded_artifact_file(&[stored], &relative);

    assert_eq!(resolved.as_deref(), Some(project_path.as_path()));
    std::fs::remove_file(&project_path).expect("artifact fixture removed");
    std::fs::remove_dir_all(project_path.parent().expect("artifact parent"))
        .expect("artifact parent removed");
}
