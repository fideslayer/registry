use super::{
    describe_report, load_runs, now_iso, runtime_failure, save_run, ApiError, AppState, Arc,
    RunStatus, StoredRun, Value,
};

/// Refresh running run operation for the product API server.
pub(crate) async fn refresh_running_run(state: &Arc<AppState>) -> Result<(), ApiError> {
    let running = state.with_db(|db| {
        Ok(load_runs(db)?.into_iter().find(|item| {
            matches!(
                item.run.status,
                RunStatus::Running | RunStatus::Initializing
            )
        }))
    })?;
    let Some(mut stored) = running else {
        return Ok(());
    };

    let response = state
        .client
        .get(format!("{}/status", state.settings.manager_base_url))
        .send()
        .await?;
    if !response.status().is_success() {
        return Ok(());
    }
    let status: Value = response.json().await?;
    merge_from_manager(&mut stored, &status);

    state.with_db(|db| save_run(db, &stored))?;
    Ok(())
}

/// Merge from manager operation for the product API server.
pub(crate) fn merge_from_manager(stored: &mut StoredRun, status: &Value) {
    let mut current = status
        .get("current")
        .cloned()
        .filter(|value| !value.is_null());
    let mut last_result = status
        .get("last_result")
        .cloned()
        .filter(|value| !value.is_null())
        .or_else(|| stored.manager_last_result.clone());

    if let Some(kubernetes) = status.get("kubernetes").filter(|value| !value.is_null()) {
        if let Some(Value::Object(current)) = current.as_mut() {
            current.insert("kubernetes".to_string(), kubernetes.clone());
        } else if let Some(Value::Object(last_result)) = last_result.as_mut() {
            last_result.insert("kubernetes".to_string(), kubernetes.clone());
        }
    }
    let source = current.clone().or_else(|| {
        last_result
            .as_ref()
            .and_then(|value| value.get("container").cloned())
    });

    let mut agent_report_summary = None;
    if let Some(agent_report) = status.get("agent_report").filter(|value| !value.is_null()) {
        let score = agent_report_score(agent_report);
        stored.run.agent_result = score.or(stored.run.agent_result);
        stored.run.confidence = score.or(stored.run.confidence);
        agent_report_summary = agent_report
            .get("summary")
            .and_then(Value::as_str)
            .map(ToString::to_string);
        stored.run.agent_summary = agent_report_summary
            .clone()
            .or_else(|| stored.run.agent_summary.clone());
        stored.run.report_answers = agent_report
            .get("answers")
            .cloned()
            .filter(|value| !value.is_null())
            .or_else(|| stored.run.report_answers.clone());
        stored.child_results = agent_report
            .get("child_results")
            .cloned()
            .filter(|value| !value.is_null())
            .or_else(|| stored.child_results.clone());
    }

    stored.manager_current = current;
    stored.manager_last_result = if stored.manager_current.is_some() {
        None
    } else {
        last_result
    };
    stored.manager_langsmith = status
        .get("langsmith")
        .cloned()
        .filter(|value| !value.is_null())
        .or_else(|| stored.manager_langsmith.clone());
    stored.harness_job_id = source
        .as_ref()
        .and_then(harness_job_id)
        .or_else(|| stored.harness_job_id.clone());
    stored.run.report = agent_report_summary
        .or_else(|| {
            describe_report(
                stored.manager_current.as_ref(),
                stored.manager_last_result.as_ref(),
            )
        })
        .or_else(|| stored.run.report.clone());
    stored.run.status = infer_run_status(
        source.as_ref(),
        stored.manager_last_result.as_ref(),
        stored.run.agent_result,
    );
    if !matches!(
        stored.run.status,
        RunStatus::Running | RunStatus::Initializing
    ) && stored.run.finished_at.is_none()
    {
        stored.run.finished_at = Some(now_iso());
    }
}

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
