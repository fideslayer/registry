use super::*;

#[test]
fn artifact_summary_explains_partial_capture() {
    let artifacts = vec![
        serde_json::json!({ "kind": "trace", "name": "full-trace", "url": "/artifacts/run/full-trace.jsonl" }),
        serde_json::json!({ "kind": "log", "name": "agent-log", "url": "/artifacts/run/agent.log" }),
    ];
    let failure = serde_json::json!({
        "browser_trace_reason": "No Playwright trace was produced because browser tracing tools never ran."
    });

    let summary = artifact_summary(&artifacts, Some(&failure), true);

    let playwright = summary
        .iter()
        .find(|item| item.kind == "playwright-trace")
        .unwrap();
    assert_eq!(playwright.status, EvidenceArtifactStatus::Missing);
    assert_eq!(playwright.requirement, ArtifactRequirementLevel::Required);
    assert_eq!(
        playwright.reason.as_deref(),
        Some("No Playwright trace was produced because browser tracing tools never ran.")
    );
    let screenshots = summary
        .iter()
        .find(|item| item.kind == "screenshot")
        .unwrap();
    assert_eq!(screenshots.status, EvidenceArtifactStatus::Missing);
}
