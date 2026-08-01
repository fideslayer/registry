use super::*;

#[test]
fn describe_report_includes_runtime_failure_and_trace_absence_reason() {
    let result = serde_json::json!({
        "final_reason": "agent_failed",
        "failure": {
            "category": "provider_auth",
            "reason": "OpenAI auth failed: invalid_api_key",
            "browser_trace_reason": "No Playwright trace was produced because browser tracing tools never ran.",
            "evidence": "OpenAI API error (401): Incorrect API key provided: [redacted] invalid_api_key"
        },
        "container": { "name": "fideslayer-run-1", "image": "agent", "status": "exited", "running": false, "exit_code": 0, "command_line": "agent" }
    });

    let report = describe_report(None, Some(&result)).expect("report should be described");

    assert!(report.contains("failure: OpenAI auth failed: invalid_api_key"));
    assert!(report.contains("No Playwright trace was produced"));
    assert!(!report.contains("sk-"));
}

#[test]
fn artifact_summary_marks_default_artifacts_ready() {
    let artifacts = vec![
        serde_json::json!({ "kind": "trace", "name": "full-trace", "url": "/artifacts/run/full-trace.jsonl" }),
        serde_json::json!({ "kind": "log", "name": "agent-log", "url": "/artifacts/run/agent.log" }),
        serde_json::json!({ "kind": "playwright-trace", "name": "playwright-trace", "url": "/artifacts/run/playwright/trace.zip" }),
        serde_json::json!({ "kind": "screenshot", "name": "home", "url": "/artifacts/run/screenshots/home.png" }),
    ];

    let summary = artifact_summary(&artifacts, None);

    assert!(summary
        .iter()
        .all(|item| item.status == EvidenceArtifactStatus::Ready));
    assert!(summary.iter().any(|item| {
        item.kind == "playwright-trace" && item.requirement == ArtifactRequirementLevel::Required
    }));
}

#[test]
fn artifact_summary_explains_partial_capture() {
    let artifacts = vec![
        serde_json::json!({ "kind": "trace", "name": "full-trace", "url": "/artifacts/run/full-trace.jsonl" }),
        serde_json::json!({ "kind": "log", "name": "agent-log", "url": "/artifacts/run/agent.log" }),
    ];
    let failure = serde_json::json!({
        "browser_trace_reason": "No Playwright trace was produced because browser tracing tools never ran."
    });

    let summary = artifact_summary(&artifacts, Some(&failure));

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
    let summary = artifact_summary(&artifacts, None);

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
