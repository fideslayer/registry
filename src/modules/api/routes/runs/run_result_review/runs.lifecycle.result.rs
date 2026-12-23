use axum::http::HeaderMap;

use super::{
    now_iso, ApiError, AppState, Run, RunExecutionTarget, RunStatus, StepStatus,
    SubmitRunResultRequest,
};
use crate::modules::api::service::flows_route_service::access_policy::SystemAction;
use crate::modules::api::service::runs_lifecycle_authorized_access::load_authorized_run;
use crate::modules::api::service::{submit_run_result_state, AgentSummarySpan};

/// Records the one-time result that a local agent submits for its Run.
pub(crate) async fn submit_run_result(
    state: &std::sync::Arc<AppState>,
    headers: &HeaderMap,
    run_id: String,
    request: SubmitRunResultRequest,
) -> Result<Run, ApiError> {
    load_authorized_run(state, headers, &run_id, SystemAction::TriggerRun).await?;
    let run = submit_run_result_state(state, &run_id, request)?;
    crate::modules::api::service::github_app_checks::publish_pr_check(state, &run_id);
    Ok(run)
}

/// Refuses a Run that already has a result, and a Run that is not a ready `local_agent` Run.
pub(crate) fn ensure_open_local_agent_run(run: &Run) -> Result<(), ApiError> {
    if run.steps.is_some() {
        return Err(ApiError::Conflict(
            "this Run already has a result".to_string(),
        ));
    }
    if run.execution_target != Some(RunExecutionTarget::LocalAgent)
        || run.status != RunStatus::Ready
    {
        return Err(ApiError::BadRequest(
            "only a ready local_agent Run accepts a submitted result".to_string(),
        ));
    }
    Ok(())
}

/// Validates a submitted result and applies it to a ready `local_agent` Run.
pub(crate) fn apply_run_result(
    run: &mut Run,
    request: SubmitRunResultRequest,
) -> Result<(), ApiError> {
    ensure_open_local_agent_run(run)?;
    if request.steps.is_empty() {
        return Err(ApiError::BadRequest(
            "a result needs at least one step".to_string(),
        ));
    }
    if !request
        .usage
        .is_none_or(|usage| usage.has_non_negative_counts())
    {
        return Err(ApiError::BadRequest(
            "usage counts must be zero or more".to_string(),
        ));
    }
    if !request
        .usage
        .is_none_or(|usage| usage.has_counts_within_limit())
    {
        return Err(ApiError::BadRequest(
            "usage counts must be 1000000000 or less".to_string(),
        ));
    }
    if !request.confidence.is_none_or(|value| (0.0..=1.0).contains(&value)) {
        return Err(ApiError::BadRequest(
            "confidence must be between 0 and 1".to_string(),
        ));
    }
    if let Some(spans) = &request.agent_summary_spans {
        let step_keys: Vec<&str> = request.steps.iter().map(|step| step.key.as_str()).collect();
        if !AgentSummarySpan::list_is_valid(spans, &step_keys, &run.flow_id) {
            return Err(ApiError::BadRequest(
                "agent_summary_spans is over a limit or has blank text, an unknown step key, another flow or an invalid range"
                    .to_string(),
            ));
        }
        if !spans.is_empty() {
            run.agent_summary = Some(spans.iter().map(|span| span.text.as_str()).collect());
        }
    }
    run.agent_summary_spans = request.agent_summary_spans;
    let any_failed = request.steps.iter().any(|step| step.status == StepStatus::Failed);
    run.status = if any_failed { RunStatus::Failed } else { RunStatus::Done };
    run.finished_at = Some(now_iso());
    run.report = request.report;
    run.report_answers = request.report_answers;
    run.confidence = request.confidence;
    run.usage = request
        .usage
        .filter(|usage| usage.counts().iter().any(Option::is_some));
    run.evidence_strength = Some(super::evidence_check::strength(&request.steps).to_string());
    run.steps = Some(request.steps);
    Ok(())
}
