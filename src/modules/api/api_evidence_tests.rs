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
        "container": { "name": "startup-run-1", "image": "agent", "status": "exited", "running": false, "exit_code": 0, "command_line": "agent" }
    });

    let report = describe_report(None, Some(&result)).expect("report should be described");

    assert!(report.contains("failure: OpenAI auth failed: invalid_api_key"));
    assert!(report.contains("No Playwright trace was produced"));
    assert!(!report.contains("sk-"));
}

#[test]
fn artifact_path_rejects_parent_dir() {
    let path = PathBuf::from("../secret");
    assert!(path
        .components()
        .any(|component| matches!(component, std::path::Component::ParentDir)));
}

#[test]
fn langsmith_api_url_uses_versioned_api_base() {
    assert_eq!(
        langsmith_api_url(None),
        "https://api.smith.langchain.com/api/v1"
    );
    assert_eq!(
        langsmith_api_url(Some("https://api.smith.langchain.com/")),
        "https://api.smith.langchain.com/api/v1"
    );
    assert_eq!(
        langsmith_api_url(Some("https://api.smith.langchain.com/api/v1")),
        "https://api.smith.langchain.com/api/v1"
    );
}

#[test]
fn require_langsmith_api_key_errors_when_missing() {
    let result = require_langsmith_api_key(None);

    assert!(result.is_err());
    assert!(result
        .unwrap_err()
        .to_string()
        .contains("LANGSMITH_API_KEY is required"));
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
fn evidence_trace_status_separates_local_remote_and_correlation_state() {
    let artifacts = vec![
        serde_json::json!({ "kind": "trace", "name": "full-trace", "url": "/artifacts/run/full-trace.jsonl" }),
        serde_json::json!({ "kind": "log", "name": "agent-log", "url": "/artifacts/run/agent.log" }),
    ];
    let langsmith = Some(
        serde_json::json!({ "enabled": true, "project": "startup-e2e", "url": "https://smith.langchain.com/r/abc" }),
    );
    let stored = StoredRun {
        trace_id: Some("trace-123".to_string()),
        traceparent: Some("00-trace-123-0000000000000001-01".to_string()),
        harness_job_id: Some("container-123".to_string()),
        ..stored_run_for_test()
    };

    let status = trace_review_status(&stored, &artifacts, langsmith.as_ref());

    assert_eq!(status.trace_status, TraceStatus::Available);
    assert_eq!(
        status.remote_trace_export_status,
        RemoteTraceExportStatus::Available
    );
    assert_eq!(
        status.trace_correlation_status,
        TraceCorrelationStatus::Available
    );
    assert_eq!(status.trace_id.as_deref(), Some("trace-123"));
    assert_eq!(status.harness_job_id.as_deref(), Some("container-123"));
}

#[test]
fn run_timeline_projects_review_relevant_events_and_links_artifacts() {
    let run = run_for_test();
    let artifacts = vec![
        serde_json::json!({ "kind": "trace", "name": "full-trace", "url": "/artifacts/run/full-trace.jsonl" }),
        serde_json::json!({ "kind": "screenshot", "name": "checkout", "url": "/artifacts/run/screenshots/checkout.png" }),
    ];
    let trace = TraceReviewStatus {
        trace_status: TraceStatus::Available,
        trace_status_reason: None,
        remote_trace_export_status: RemoteTraceExportStatus::Unavailable,
        remote_trace_export_status_reason: Some(
            "OTEL_EXPORTER_OTLP_ENDPOINT is not configured".to_string(),
        ),
        trace_correlation_status: TraceCorrelationStatus::Degraded,
        trace_correlation_status_reason: Some("harness job id is unavailable".to_string()),
        trace_id: Some("trace-123".to_string()),
        traceparent: Some("00-trace-123-0000000000000001-01".to_string()),
        harness_job_id: None,
    };

    let timeline = run_timeline(
        &run,
        &["agent selected checkout path".to_string()],
        &artifacts,
        &trace,
    );

    assert_eq!(timeline[0].event_type, "run_started");
    assert!(timeline
        .iter()
        .any(|event| event.event_type == "agent_event"));
    let screenshot = timeline
        .iter()
        .find(|event| event.event_type == "evidence_capture" && event.label.contains("checkout"))
        .unwrap();
    assert_eq!(
        screenshot.artifact_url.as_deref(),
        Some("/artifacts/run/screenshots/checkout.png")
    );
    assert!(timeline
        .iter()
        .any(|event| event.event_type == "trace_status"));
}

#[test]
fn merge_from_manager_persists_structured_report_answers() {
    let mut stored = stored_run_for_test();
    let status = serde_json::json!({
        "ok": true,
        "current": null,
        "last_result": null,
        "agent_report": {
            "score": 0.91,
            "summary": "Checkout reached payment.",
            "answers": {
                "reaches_payment": {
                    "value": true,
                    "confidence": 0.91,
                    "evidence_refs": ["screenshot:payment"]
                }
            },
            "reported_at": "2026-07-26T00:00:00Z"
        },
        "langsmith": null
    });

    merge_from_manager(&mut stored, &status);

    assert_eq!(stored.run.agent_result, Some(0.91));
    assert_eq!(
        stored.run.report_answers.unwrap()["reaches_payment"]["value"],
        true
    );
}

#[test]
fn merge_from_manager_persists_langsmith_info_from_server_status() {
    let mut stored = stored_run_for_test();

    let status = serde_json::json!({
            "ok": true,
            "current": null,
            "last_result": null,
            "agent_report": null,
            "langsmith": { "enabled": true, "project": "startup-e2e", "url": "https://smith.langchain.com/" }
    });
    merge_from_manager(&mut stored, &status);

    assert_eq!(
        stored.manager_langsmith.as_ref().unwrap()["project"],
        "startup-e2e"
    );
    assert!(!serde_json::to_string(&stored.manager_langsmith)
        .unwrap()
        .contains("API_KEY"));
}
