use super::*;

fn local_agent_run() -> Run {
    Run {
        execution_target: Some(RunExecutionTarget::LocalAgent),
        status: RunStatus::Ready,
        ..run_for_test()
    }
}

fn step(key: &str, status: StepStatus, evidence: Vec<&str>) -> RunStepResult {
    RunStepResult {
        key: key.to_string(),
        status,
        duration_ms: Some(10),
        note: None,
        evidence: evidence.into_iter().map(str::to_string).collect(),
        evidence_kinds: Vec::new(),
    }
}

fn result_request(steps: Vec<RunStepResult>) -> SubmitRunResultRequest {
    SubmitRunResultRequest {
        steps,
        report: Some("checked".to_string()),
        agent_summary_spans: None,
        report_answers: None,
        confidence: Some(0.9),
        usage: None,
    }
}

#[path = "../api_runs_result_tests/artifact_upload_gate/artifact_upload_gate.rs"]
mod artifact_upload_gate;
#[path = "../api_runs_result_tests/artifact_upload_gate/artifact_upload_gate_refusals.rs"]
mod artifact_upload_gate_refusals;
#[path = "../api_runs_result_tests/artifact_upload_gate/artifact_upload_gate_support.rs"]
mod artifact_upload_gate_support;
#[path = "../api_runs_result_tests/concurrent_submit.rs"]
mod concurrent_submit;
#[path = "../api_runs_result_tests/result_evidence_submit.rs"]
mod result_evidence_submit;
#[path = "../api_runs_result_tests/result_outcomes.rs"]
mod result_outcomes;
#[path = "../api_runs_result_tests/result_rejections.rs"]
mod result_rejections;
#[path = "../api_runs_result_tests/result_summary_spans.rs"]
mod result_summary_spans;
#[path = "../api_runs_result_tests/usage/result_usage.rs"]
mod result_usage;
#[path = "../api_runs_result_tests/usage/result_usage_storage.rs"]
mod result_usage_storage;
#[path = "../api_runs_result_tests/summary_span_checks/summary_span_checks.rs"]
mod summary_span_checks;
#[path = "../api_runs_result_tests/summary_span_checks/summary_span_limits.rs"]
mod summary_span_limits;
#[path = "../api_runs_result_tests/update_keeps_result.rs"]
mod update_keeps_result;
