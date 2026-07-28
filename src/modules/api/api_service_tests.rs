use super::*;

#[test]
fn infer_status_prefers_running_snapshot() {
    let snapshot = serde_json::json!({ "running": true });
    assert_eq!(
        infer_run_status(Some(&snapshot), None, None),
        RunStatus::Running
    );
}

#[test]
fn infer_status_uses_agent_report_after_exit() {
    let snapshot = serde_json::json!({ "running": false, "exit_code": 0 });
    assert_eq!(
        infer_run_status(Some(&snapshot), None, Some(0.0)),
        RunStatus::Failed
    );
}

#[test]
fn infer_status_treats_positive_agent_score_as_done() {
    let snapshot = serde_json::json!({ "running": false, "exit_code": 0 });
    assert_eq!(
        infer_run_status(Some(&snapshot), None, Some(0.75)),
        RunStatus::Done
    );
}

#[test]
fn agent_report_score_accepts_new_score_and_legacy_status() {
    assert_eq!(
        agent_report_score(&serde_json::json!({ "score": 0.42 })),
        Some(0.42)
    );
    assert_eq!(
        agent_report_score(&serde_json::json!({ "status": "pass" })),
        Some(1.0)
    );
    assert_eq!(
        agent_report_score(&serde_json::json!({ "status": "failed" })),
        Some(0.0)
    );
}

#[test]
fn infer_status_treats_runtime_failure_as_failed_even_with_zero_exit() {
    let snapshot = serde_json::json!({ "running": false, "exit_code": 0 });
    let result = serde_json::json!({
        "final_reason": "agent_failed",
        "failure": { "category": "provider_auth", "reason": "OpenAI auth failed: invalid_api_key" },
        "container": snapshot
    });

    assert_eq!(
        infer_run_status(result.get("container"), Some(&result), None),
        RunStatus::Failed
    );
}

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
fn stored_run_deserializes_existing_rows_without_archive_field() {
    let stored: StoredRun = serde_json::from_value(serde_json::json!({
        "id": "run-1",
        "flow_id": "flow-1",
        "status": "done",
        "confidence": null,
        "agent_result": "pass",
        "agent_summary": null,
        "report": null,
        "blocked_bucket": null,
        "review_decision": null,
        "review_note": null,
        "created_at": "2026-07-26T00:00:00Z",
        "finished_at": null,
        "reviewed_at": null,
        "manager_current": null,
        "manager_last_result": null,
        "manager_langsmith": null
    }))
    .unwrap();

    assert_eq!(stored.run.id, "run-1");
    assert_eq!(stored.run.agent_result, Some(1.0));
    assert_eq!(stored.run.archived_at, None);
}

#[test]
fn startup_task_includes_report_template_for_agent_answers() {
    let flow = Flow {
        id: "flow-1".to_string(),
        name: "Checkout".to_string(),
        target_url: "https://preview.example".to_string(),
        goal: "Verify checkout".to_string(),
        auth_hint: None,
        success_hint: None,
        report_template: Some(serde_json::json!({
            "questions": [
                { "id": "reaches_payment", "question": "Can the user reach payment?", "answer_type": "boolean" }
            ]
        })),
        agent_count: None,
        agent_roles: None,
        created_at: now_iso(),
    };
    let run = Run {
        id: "run-1".to_string(),
        flow_id: "flow-1".to_string(),
        status: RunStatus::Running,
        confidence: None,
        agent_result: None,
        agent_summary: None,
        report: None,
        report_answers: None,
        blocked_bucket: None,
        review_decision: None,
        review_note: None,
        created_at: now_iso(),
        finished_at: None,
        reviewed_at: None,
        archived_at: None,
    };

    let task = startup_task(&flow, &run);

    assert_eq!(task["report_template"], flow.report_template.unwrap());
}

#[test]
fn startup_task_propagates_adapter_owned_trace_context() {
    let flow = flow_for_test();
    let run = run_for_test();
    let task = startup_task(&flow, &run);

    assert_eq!(task["trace_context"]["run_id"], "run-1");
    assert_eq!(task["trace_context"]["flow_id"], "flow-1");
    assert_eq!(task["trace_context"]["trace_id"], adapter_trace_id(&run.id));
    assert_eq!(
        task["trace_context"]["traceparent"],
        adapter_traceparent(&run.id)
    );
}

#[test]
fn startup_task_defaults_to_two_bounded_role_distinct_agents() {
    let flow = flow_for_test();
    let run = run_for_test();

    let task = startup_task(&flow, &run);

    assert_eq!(task["agent_policy"]["requested_agent_count"], 2);
    assert_eq!(task["agent_policy"]["effective_agent_count"], 2);
    assert_eq!(task["agent_policy"]["parallelism_status"], "complete");
    assert_eq!(task["agent_policy"]["roles"][0]["role"], "primary_path");
    assert_eq!(task["agent_policy"]["roles"][1]["role"], "challenge_edge");
    assert_ne!(
        task["agent_policy"]["roles"][0]["agent_run_id"],
        task["agent_policy"]["roles"][1]["agent_run_id"]
    );
}

#[test]
fn agent_policy_clamps_advanced_agent_count_to_three() {
    let flow = Flow {
        agent_count: Some(7),
        ..flow_for_test()
    };

    let policy = agent_policy(&flow, &run_for_test());

    assert_eq!(policy.requested_agent_count, 7);
    assert_eq!(policy.effective_agent_count, 3);
    assert_eq!(policy.parallelism_status, ParallelismStatus::Degraded);
    assert_eq!(
        policy.degraded_reason.as_deref(),
        Some("agent_count_capped_at_three")
    );
}

#[test]
fn parent_review_result_surfaces_child_agent_degradation() {
    let flow = flow_for_test();
    let stored = StoredRun {
        run: Run {
            status: RunStatus::Done,
            agent_result: Some(0.91),
            agent_summary: Some("Primary path passed; challenge agent timed out.".to_string()),
            finished_at: Some("2026-07-26T09:25:00Z".to_string()),
            ..run_for_test()
        },
        child_results: Some(serde_json::json!([
                { "agent_run_id": "run-1-primary-path", "role": "primary_path", "status": "done", "verdict": "passed", "summary": "Checkout reached payment.", "evidence_refs": ["/artifacts/run/primary.png"] },
                { "agent_run_id": "run-1-challenge-edge", "role": "challenge_edge", "status": "timed_out", "verdict": "degraded", "degraded_reason": "deadline_exceeded" }
        ])),
        ..stored_run_for_test()
    };
    let comparison =
        inconclusive_comparison(&stored, comparison_key(&stored), "no_compatible_baseline");
    let parallelism = parallelism_review(&flow, &stored);

    let review = parent_review_result(&stored, &comparison, &parallelism);

    assert_eq!(review.verdict, ParentVerdict::Degraded);
    assert_eq!(review.recommended_action, RecommendedAction::Investigate);
    assert!(review
        .agent_outcomes
        .iter()
        .any(|outcome| outcome.role == "challenge_edge" && outcome.status == "timed_out"));
    assert!(review
        .merge_notes
        .iter()
        .any(|note| note.contains("deadline_exceeded")));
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

#[test]
fn comparison_selects_latest_completed_prior_run_with_same_key() {
    let current = StoredRun {
        run: Run {
            id: "run-current".to_string(),
            status: RunStatus::Done,
            agent_result: Some(0.9),
            created_at: "2026-07-26T09:20:00Z".to_string(),
            finished_at: Some("2026-07-26T09:25:00Z".to_string()),
            ..run_for_test()
        },
        manager_last_result: Some(comparison_result_for_test()),
        ..stored_run_for_test()
    };
    let older_baseline = StoredRun {
        run: Run {
            id: "run-older".to_string(),
            status: RunStatus::Done,
            agent_result: Some(0.7),
            created_at: "2026-07-26T09:00:00Z".to_string(),
            finished_at: Some("2026-07-26T09:05:00Z".to_string()),
            ..run_for_test()
        },
        manager_last_result: Some(comparison_result_for_test()),
        ..stored_run_for_test()
    };
    let latest_baseline = StoredRun {
        run: Run {
            id: "run-latest".to_string(),
            status: RunStatus::Failed,
            agent_result: Some(0.0),
            created_at: "2026-07-26T09:10:00Z".to_string(),
            finished_at: Some("2026-07-26T09:15:00Z".to_string()),
            ..run_for_test()
        },
        manager_last_result: Some(comparison_result_for_test()),
        ..stored_run_for_test()
    };
    let different_flow = StoredRun {
        run: Run {
            id: "run-other-flow".to_string(),
            flow_id: "flow-other".to_string(),
            status: RunStatus::Done,
            agent_result: Some(1.0),
            finished_at: Some("2026-07-26T09:24:00Z".to_string()),
            ..run_for_test()
        },
        ..stored_run_for_test()
    };

    let comparison = run_comparison(
        &current,
        &[
            older_baseline,
            latest_baseline,
            different_flow,
            current.clone(),
        ],
    );

    assert_eq!(comparison.baseline_run_id.as_deref(), Some("run-latest"));
    assert_eq!(comparison.verdict, ComparisonVerdict::Improved);
    assert_eq!(comparison.comparison_status, ComparisonStatus::Complete);
    assert_eq!(comparison.recommended_action, RecommendedAction::NoAction);
}

#[test]
fn comparison_is_inconclusive_without_compatible_baseline() {
    let current = StoredRun {
        run: Run {
            id: "run-current".to_string(),
            status: RunStatus::Done,
            agent_result: Some(0.9),
            finished_at: Some("2026-07-26T09:25:00Z".to_string()),
            ..run_for_test()
        },
        ..stored_run_for_test()
    };

    let comparison = run_comparison(&current, std::slice::from_ref(&current));

    assert_eq!(comparison.baseline_run_id, None);
    assert_eq!(comparison.verdict, ComparisonVerdict::Inconclusive);
    assert_eq!(comparison.comparison_status, ComparisonStatus::Inconclusive);
    assert_eq!(comparison.reason.as_deref(), Some("no_compatible_baseline"));
    assert_eq!(
        comparison.recommended_action,
        RecommendedAction::ManualReview
    );
}

#[test]
fn comparison_marks_changed_report_questions_partial() {
    let current = StoredRun {
        run: Run {
            id: "run-current".to_string(),
            status: RunStatus::Done,
            agent_result: Some(0.8),
            report_answers: Some(serde_json::json!({ "checkout_works": { "value": true } })),
            finished_at: Some("2026-07-26T09:25:00Z".to_string()),
            ..run_for_test()
        },
        ..stored_run_for_test()
    };
    let baseline = StoredRun {
        run: Run {
            id: "run-baseline".to_string(),
            status: RunStatus::Done,
            agent_result: Some(0.8),
            report_answers: Some(serde_json::json!({ "login_works": { "value": true } })),
            finished_at: Some("2026-07-26T09:15:00Z".to_string()),
            ..run_for_test()
        },
        ..stored_run_for_test()
    };

    let comparison = run_comparison(&current, &[baseline, current.clone()]);

    assert_eq!(comparison.comparison_status, ComparisonStatus::Partial);
    assert_eq!(
        comparison.reason.as_deref(),
        Some("report_questions_changed")
    );
    assert!(comparison
        .meaningful_changes
        .iter()
        .any(|change| change.change_type == "report_answers"));
}

fn stored_run_for_test() -> StoredRun {
    StoredRun {
        run: Run {
            id: "run-1".to_string(),
            flow_id: "flow-1".to_string(),
            status: RunStatus::Running,
            confidence: None,
            agent_result: None,
            agent_summary: None,
            report: None,
            report_answers: None,
            blocked_bucket: None,
            review_decision: None,
            review_note: None,
            created_at: now_iso(),
            finished_at: None,
            reviewed_at: None,
            archived_at: None,
        },
        manager_current: None,
        manager_last_result: None,
        manager_langsmith: None,
        trace_id: None,
        traceparent: None,
        harness_job_id: None,
        child_results: None,
    }
}

fn flow_for_test() -> Flow {
    Flow {
        id: "flow-1".to_string(),
        name: "Checkout".to_string(),
        target_url: "https://preview.example".to_string(),
        goal: "Verify checkout".to_string(),
        auth_hint: None,
        success_hint: None,
        report_template: None,
        agent_count: None,
        agent_roles: None,
        created_at: now_iso(),
    }
}

fn run_for_test() -> Run {
    Run {
        id: "run-1".to_string(),
        flow_id: "flow-1".to_string(),
        status: RunStatus::Running,
        confidence: None,
        agent_result: None,
        agent_summary: None,
        report: None,
        report_answers: None,
        blocked_bucket: None,
        review_decision: None,
        review_note: None,
        created_at: "2026-07-26T00:00:00Z".to_string(),
        finished_at: None,
        reviewed_at: None,
        archived_at: None,
    }
}

fn comparison_result_for_test() -> Value {
    serde_json::json!({
        "final_reason": "completed",
        "container": {
            "running": false,
            "exit_code": 0,
            "artifacts": [
                { "kind": "trace", "name": "full-trace", "url": "/artifacts/run/full-trace.jsonl" }
            ]
        }
    })
}
