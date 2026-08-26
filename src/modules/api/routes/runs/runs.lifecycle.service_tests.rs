use super::{
    apply_manager_stop_result, ensure_local_agent_handoff, Run, RunExecutionTarget, RunStatus,
    StoredRun,
};
use crate::modules::api::service::{now_iso, RunTrigger};

fn stored_run() -> StoredRun {
    StoredRun {
        run: Run {
            id: "run-1".to_string(),
            flow_id: "flow-1".to_string(),
            report_snapshots: Vec::new(),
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
            environment: None,
            execution_target: None,
        },
        manager_current: Some(serde_json::json!({ "running": true })),
        manager_last_result: None,
        manager_langsmith: None,
        trace_id: None,
        traceparent: None,
        harness_job_id: None,
        child_results: None,
    }
}

#[test]
fn manager_stop_success_clears_current_state_and_records_result() {
    let mut stored = stored_run();
    let result = serde_json::json!({ "summary": "stopped" });

    apply_manager_stop_result(&mut stored, Ok(result.clone()));

    assert_eq!(stored.run.status, RunStatus::Stopped);
    assert!(stored.run.finished_at.is_some());
    assert_eq!(stored.manager_current, None);
    assert_eq!(stored.manager_last_result, Some(result));
    assert_eq!(stored.run.report, None);
}

#[test]
fn manager_stop_failure_stops_run_and_preserves_manager_snapshot() {
    let mut stored = stored_run();

    apply_manager_stop_result(&mut stored, Err("HTTP 502 Bad Gateway".to_string()));

    assert_eq!(stored.run.status, RunStatus::Stopped);
    assert!(stored.run.finished_at.is_some());
    assert_eq!(
        stored.manager_current,
        Some(serde_json::json!({ "running": true }))
    );
    assert_eq!(stored.manager_last_result, None);
    assert_eq!(
        stored.run.report.as_deref(),
        Some("manager stop failed: HTTP 502 Bad Gateway")
    );
}

#[test]
fn local_agent_handoff_is_allowed_without_starting_managed_runtime() {
    assert!(ensure_local_agent_handoff(RunExecutionTarget::LocalAgent).is_ok());
}

#[test]
fn managed_remote_execution_is_rejected_until_available() {
    let error = ensure_local_agent_handoff(RunExecutionTarget::Remote)
        .expect_err("managed remote execution must remain unavailable");

    assert_eq!(
        error.to_string(),
        "bad request: managed remote execution is not available yet"
    );
}
