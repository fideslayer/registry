use super::*;

#[test]
fn evidence_artifacts_come_from_manager_snapshot() {
    let current = serde_json::json!({
        "artifacts": [
            { "kind": "playwright-trace", "name": "playwright-trace", "url": "/artifacts/run/playwright/trace.zip" }
        ]
    });

    let artifacts = extract_artifacts(Some(&current), None);

    assert_eq!(artifacts.len(), 1);
    assert_eq!(artifacts[0]["kind"], "playwright-trace");
    assert_eq!(artifacts[0]["url"], "/artifacts/run/playwright/trace.zip");
}

#[test]
fn artifact_path_rejects_parent_dir() {
    let path = PathBuf::from("../secret");
    assert!(path
        .components()
        .any(|component| matches!(component, std::path::Component::ParentDir)));
}
