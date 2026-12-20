use super::*;

#[test]
fn artifact_manifest_adds_durable_object_refs_and_blocks_missing_required_report() {
    let artifacts = vec![
        serde_json::json!({ "kind": "playwright-trace", "name": "playwright-trace", "url": "/artifacts/run/playwright/trace.zip" }),
        serde_json::json!({ "kind": "log", "name": "agent-log", "url": "/artifacts/run/agent.log" }),
    ];
    let stored = stored_run_for_test();

    let manifest = artifact_manifest(&stored, &artifacts, None);

    let summary = artifact_summary(&artifacts, None, true);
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
