/// Harness job id operation for the product API server.
fn harness_job_id(source: &Value) -> Option<String> {
    source
        .get("container_id")
        .or_else(|| source.get("name"))
        .and_then(Value::as_str)
        .filter(|value| !value.trim().is_empty())
        .map(ToString::to_string)
}

/// Infer run status operation for the product API server.
pub(crate) fn infer_run_status(
    source: Option<&Value>,
    result: Option<&Value>,
    agent_result: Option<f64>,
) -> RunStatus {
    if source
        .and_then(|value| value.get("running"))
        .and_then(Value::as_bool)
        == Some(true)
    {
        return RunStatus::Running;
    }
    if result
        .and_then(|value| value.get("final_reason"))
        .and_then(Value::as_str)
        == Some("stopped")
    {
        return RunStatus::Stopped;
    }
    if result.and_then(runtime_failure).is_some() {
        return RunStatus::Failed;
    }
    if let Some(agent_result) = agent_result {
        if agent_result <= 0.0 {
            return RunStatus::Failed;
        }
        return RunStatus::Done;
    }
    if let Some(exit_code) = source
        .and_then(|value| value.get("exit_code"))
        .and_then(Value::as_i64)
    {
        return if exit_code == 0 {
            RunStatus::Done
        } else {
            RunStatus::Failed
        };
    }
    if source.is_none() {
        RunStatus::Initializing
    } else {
        RunStatus::Done
    }
}

/// Status from current operation for the product API server.
#[expect(
    dead_code,
    reason = "managed remote execution remains unavailable while the runtime is WIP"
)]
pub(crate) fn status_from_current(current: Option<&Value>) -> Value {
    serde_json::json!({ "ok": true, "current": current, "last_result": null, "agent_report": null, "langsmith": null })
}

/// Agent report score operation for the product API server.
pub(crate) fn agent_report_score(agent_report: &Value) -> Option<f64> {
    agent_report
        .get("score")
        .and_then(Value::as_f64)
        .filter(|score| (0.0..=1.0).contains(score) && score.is_finite())
        .or_else(|| legacy_agent_status_score(agent_report))
}

/// Legacy agent status score operation for the product API server.
fn legacy_agent_status_score(agent_report: &Value) -> Option<f64> {
    match agent_report.get("status").and_then(Value::as_str) {
        Some("pass") => Some(1.0),
        Some("failed") => Some(0.0),
        _ => None,
    }
}
