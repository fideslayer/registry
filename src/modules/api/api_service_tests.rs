use std::path::PathBuf;

use serde_json::Value;

use super::service::*;

#[path = "api_artifacts_tests.rs"]
mod artifacts_tests;
#[path = "api_auth_test_support.rs"]
mod auth_test_support;
#[path = "api_environment_tests.rs"]
mod environment_tests;
#[path = "api_evidence_tests.rs"]
mod evidence_tests;
#[path = "api_mcp_tests.rs"]
mod mcp_tests;
#[path = "api_parallel_tests.rs"]
mod parallel_tests;
#[path = "api_runs_tests.rs"]
mod runs_tests;
#[path = "api_settings_tests.rs"]
mod settings_tests;
#[path = "api_system_members_tests.rs"]
mod system_members_tests;
#[path = "api_systems_tests.rs"]
mod systems_tests;
#[path = "api_user_management_tests.rs"]
mod user_management_tests;
#[path = "api_validations_domain_tests.rs"]
mod validations_domain_tests;
#[path = "api_validations_tests.rs"]
mod validations_tests;
#[path = "api_versioning_tests.rs"]
mod versioning_tests;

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
            trigger: RunTrigger::Manual,
            schedule_id: None,
            scheduled_for: None,
            environment_key: None,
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
        system_id: Some("marketing".to_string()),
        id: "flow-1".to_string(),
        name: "Checkout".to_string(),
        site_url: "https://preview.example".to_string(),
        environments: std::collections::BTreeMap::new(),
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
        trigger: RunTrigger::Manual,
        schedule_id: None,
        scheduled_for: None,
        environment_key: None,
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
