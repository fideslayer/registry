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
    assert_eq!(stored.run.environment, None);
}

#[test]
fn stored_run_deserializes_block_review_decision() {
    let stored: StoredRun = serde_json::from_value(serde_json::json!({
        "id": "run-1",
        "flow_id": "flow-1",
        "status": "blocked",
        "confidence": null,
        "agent_result": null,
        "agent_summary": null,
        "report": "Checkout failed before payment.",
        "blocked_bucket": "product_bug",
        "review_decision": "block",
        "review_note": "Do not ship checkout regression.",
        "created_at": "2026-07-26T00:00:00Z",
        "finished_at": null,
        "reviewed_at": "2026-07-26T01:00:00Z",
        "manager_current": null,
        "manager_last_result": null,
        "manager_langsmith": null
    }))
    .unwrap();

    assert_eq!(stored.run.review_decision, Some(ReviewDecision::Block));
}

#[test]
fn stored_run_deserializes_a_system_scoped_environment_reference() {
    let stored: StoredRun = serde_json::from_value(serde_json::json!({
        "id": "run-1",
        "flow_id": "flow-1",
        "status": "ready",
        "confidence": null,
        "agent_result": null,
        "agent_summary": null,
        "report": null,
        "blocked_bucket": null,
        "review_decision": null,
        "review_note": null,
        "created_at": "2026-07-26T00:00:00Z",
        "finished_at": null,
        "reviewed_at": null,
        "environment": {
            "system_id": "00000000-0000-0000-0000-000000000001",
            "key": "staging"
        },
        "manager_current": null,
        "manager_last_result": null,
        "manager_langsmith": null
    }))
    .expect("run with environment reference");

    assert_eq!(
        stored.run.environment.expect("environment").system_id(),
        "00000000-0000-0000-0000-000000000001"
    );
}

#[test]
fn startup_task_includes_report_template_for_agent_answers() {
    let flow = Flow {
        system_id: Some("marketing".to_string()),
        id: "flow-1".to_string(),
        name: "Checkout".to_string(),
        skill: "Verify checkout".to_string(),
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
        deleted_at: None,
        trigger: RunTrigger::Manual,
        schedule_id: None,
        scheduled_for: None,
        environment_key: None,
        environment: None,
        execution_target: None,
    };

    let settings = EnvironmentSettings::default();
    let task = startup_task(&flow, &run, &settings);

    assert!(task.get("report_template").is_none());
}

#[test]
fn startup_task_never_uses_a_flow_owned_target_url() {
    let flow = flow_for_test();
    let run = run_for_test();
    let settings = EnvironmentSettings {
        environments: std::collections::BTreeMap::new(),
    };

    let task = startup_task(&flow, &run, &settings);

    assert_eq!(task["site_url"], serde_json::Value::Null);
    assert_eq!(task["prompt"], flow.skill);
    assert!(task.get("target_url").is_none());
}

#[test]
fn startup_task_propagates_adapter_owned_trace_context() {
    let flow = flow_for_test();
    let run = run_for_test();
    let settings = EnvironmentSettings::default();
    let task = startup_task(&flow, &run, &settings);

    assert_eq!(task["trace_context"]["run_id"], "run-1");
    assert_eq!(task["trace_context"]["flow_id"], "flow-1");
    assert_eq!(task["trace_context"]["trace_id"], adapter_trace_id(&run.id));
    assert_eq!(
        task["trace_context"]["traceparent"],
        adapter_traceparent(&run.id)
    );
}
