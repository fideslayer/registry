use super::*;
pub(super) fn stored_run_for_test() -> StoredRun {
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
            reviewer_kind: None,
            archived_at: None,
            deleted_at: None,
            trigger: RunTrigger::Manual,
            environment: None,
            execution_target: None,
            steps: None,
            evidence_strength: None,
            agent_summary_spans: None,
            usage: None,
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

pub(super) fn flow_for_test() -> Flow {
    Flow {
        system_id: Some("00000000-0000-0000-0000-000000000001".to_string()),
        id: "flow-1".to_string(),
        name: "Checkout".to_string(),
        instructions: "Verify checkout".to_string(),
        mermaid_flowchart: "flowchart TD\nStart --> Complete".to_string(),
        report_ids: Vec::new(),
        tags: crate::modules::api::tags::Tags::default(),
        created_at: now_iso(),
    }
}

pub(super) fn run_for_test() -> Run {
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
        reviewer_kind: None,
        archived_at: None,
        deleted_at: None,
        trigger: RunTrigger::Manual,
        environment: None,
        execution_target: None,
        steps: None,
        evidence_strength: None,
        agent_summary_spans: None,
        usage: None,
    }
}

pub(super) fn comparison_result_for_test() -> Value {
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
