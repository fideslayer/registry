use super::{
    agent_report_score, describe_report, harness_job_id, infer_run_status, now_iso, RunStatus,
    StoredRun, Value,
};

/// Merges manager status fields into the persisted run representation.
pub(crate) fn merge_from_manager(stored: &mut StoredRun, status: &Value) {
    if stored.run.clear_unfinished_pass() {
        tracing::info!(run_id = %stored.run.id, "clearing an earlier pass before save: the Run had no result");
    }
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
