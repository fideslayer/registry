#[test]
fn run_progress_completes_checks_when_report_is_ready() {
    let stored = StoredRun {
        run: Run {
            status: RunStatus::Done,
            agent_result: Some(0.84),
            agent_summary: Some("Real container smoke completed.".to_string()),
            report: Some("Reached payment and captured evidence.".to_string()),
            finished_at: Some("2026-07-26T00:03:00Z".to_string()),
            ..run_for_test()
        },
        manager_last_result: Some(serde_json::json!({ "status": "exited" })),
        ..stored_run_for_test()
    };
    let summary = vec![EvidenceArtifactSummary {
        kind: "screenshot".to_string(),
        label: "Checkout screenshot".to_string(),
        status: EvidenceArtifactStatus::Ready,
        requirement: ArtifactRequirementLevel::Conditional,
        url: Some("/artifacts/run/screenshots/checkout.png".to_string()),
        reason: None,
    }];

    let progress = run_progress(&stored, &summary, &[]);

    assert_eq!(progress[2].phase, RunProgressPhase::RunningChecks);
    assert_eq!(progress[2].state, RunProgressState::Complete);
    assert_eq!(progress[4].phase, RunProgressPhase::ReportReady);
    assert_eq!(progress[4].state, RunProgressState::Complete);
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
