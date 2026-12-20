use super::*;

#[test]
fn artifact_summary_marks_default_artifacts_ready() {
    let artifacts = vec![
        serde_json::json!({ "kind": "trace", "name": "full-trace", "url": "/artifacts/run/full-trace.jsonl" }),
        serde_json::json!({ "kind": "log", "name": "agent-log", "url": "/artifacts/run/agent.log" }),
        serde_json::json!({ "kind": "playwright-trace", "name": "playwright-trace", "url": "/artifacts/run/playwright/trace.zip" }),
        serde_json::json!({ "kind": "screenshot", "name": "home", "url": "/artifacts/run/screenshots/home.png" }),
    ];

    let summary = artifact_summary(&artifacts, None, true);

    assert!(summary
        .iter()
        .all(|item| item.status == EvidenceArtifactStatus::Ready));
    assert!(summary.iter().any(|item| {
        item.kind == "playwright-trace" && item.requirement == ArtifactRequirementLevel::Required
    }));
}
