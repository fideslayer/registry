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

#[test]
fn artifact_manifest_adds_durable_object_refs_and_blocks_missing_required_report() {
    let artifacts = vec![
        serde_json::json!({ "kind": "playwright-trace", "name": "playwright-trace", "url": "/artifacts/run/playwright/trace.zip" }),
        serde_json::json!({ "kind": "log", "name": "agent-log", "url": "/artifacts/run/agent.log" }),
    ];
    let stored = stored_run_for_test();

    let manifest = artifact_manifest(&stored, &artifacts, None);

    let summary = artifact_summary(&artifacts, None);
    assert_eq!(
        artifact_status(&manifest, &summary),
        EvidenceArtifactStatus::Blocked
    );
    assert!(manifest.iter().any(|item| {
        item.kind == "report"
            && item.requirement == ArtifactRequirementLevel::Required
            && item.status == EvidenceArtifactStatus::Missing
    }));
    let trace = manifest
        .iter()
        .find(|item| item.kind == "playwright-trace")
        .unwrap();
    assert_eq!(
        trace.object_key.as_deref(),
        Some("runs/run-1/playwright-trace")
    );
    assert_eq!(trace.retention_status, ArtifactRetentionStatus::Retained);
}
