use axum::http::HeaderMap;

use super::{
    now_iso, ApiError, AppState, Run, RunExecutionTarget, RunStatus, StepStatus,
    SubmitRunResultRequest,
};
use crate::modules::api::service::flows_route_service::access_policy::SystemAction;
use crate::modules::api::service::runs_lifecycle_authorized_access::load_authorized_run;
use crate::modules::api::service::submit_run_result_state;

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

/// Validates a submitted result and applies it to a ready `local_agent` Run.
pub(crate) fn apply_run_result(
    run: &mut Run,
    request: SubmitRunResultRequest,
) -> Result<(), ApiError> {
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
    if request.steps.is_empty() {
        return Err(ApiError::BadRequest(
            "a result needs at least one step".to_string(),
        ));
    }
    if !request.usage.is_none_or(|usage| usage.has_only_counts()) {
        return Err(ApiError::BadRequest(
            "usage counts must be zero or more".to_string(),
        ));
    }
    if !request.confidence.is_none_or(|value| (0.0..=1.0).contains(&value)) {
        return Err(ApiError::BadRequest(
            "confidence must be between 0 and 1".to_string(),
        ));
    }
    let any_failed = request.steps.iter().any(|step| step.status == StepStatus::Failed);
    let has_evidence = request.steps.iter().any(|step| !step.evidence.is_empty());
    run.status = if any_failed { RunStatus::Failed } else { RunStatus::Done };
    run.finished_at = Some(now_iso());
    run.report = request.report;
    run.report_answers = request.report_answers;
    run.confidence = request.confidence;
    run.usage = request.usage;
    run.evidence_strength = Some(if has_evidence { "standard" } else { "weaker" }.to_string());
    run.steps = Some(request.steps);
    Ok(())
}
