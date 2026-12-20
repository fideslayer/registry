use super::*;

#[test]
fn missing_playwright_trace_blocks_clean_artifact_status() {
    let artifacts = vec![
        serde_json::json!({ "kind": "trace", "name": "full-trace", "url": "/artifacts/run/full-trace.jsonl" }),
        serde_json::json!({ "kind": "log", "name": "agent-log", "url": "/artifacts/run/agent.log" }),
        serde_json::json!({ "kind": "screenshot", "name": "home", "url": "/artifacts/run/screenshots/home.png" }),
    ];
    let stored = StoredRun {
        run: Run {
            report: Some("Report ready".to_string()),
            ..run_for_test()
        },
        ..stored_run_for_test()
    };

    let manifest = artifact_manifest(&stored, &artifacts, None);
    let summary = artifact_summary(&artifacts, None, true);

    assert!(summary.iter().any(|item| {
        item.kind == "playwright-trace"
            && item.requirement == ArtifactRequirementLevel::Required
            && item.status == EvidenceArtifactStatus::Missing
    }));
    assert_eq!(
        artifact_status(&manifest, &summary),
        EvidenceArtifactStatus::Blocked
    );
}
