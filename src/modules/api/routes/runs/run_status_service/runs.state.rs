use super::{
    apply_run_result, empty_to_none, load_run, now_iso, save_run, ApiError, AppState,
    ReviewDecision, ReviewerKind, Run, RunStatus, StepStatus, SubmitRunResultRequest,
    UpdateRunRequest,
};
use super::runs_crud_service::apply_update;
use super::evidence_requirements_store::load_requirements;
use super::runs_lifecycle_service::evidence_check::{check_requirements, strength};
use super::runs_lifecycle_service::evidence_rule::{refusal, rule_covering};

/// Stop a run locally without calling the runtime manager.
pub(crate) fn stop_run_state(state: &AppState, run_id: &str) -> Result<Run, ApiError> {
    let mut stored = state.with_db(|db| load_run(db, run_id)?.ok_or(ApiError::NotFound))?;
    stored.run.status = RunStatus::Stopped;
    stored.run.finished_at.get_or_insert_with(now_iso);
    state.with_db(|db| save_run(db, &stored))?;
    Ok(stored.run)
}

/// Records a review decision through shared product state transitions.
pub(crate) fn review_run_state(
    state: &AppState,
    run_id: &str,
    decision: ReviewDecision,
    note: Option<String>,
) -> Result<Run, ApiError> {
    use crate::modules::api::service::runs_lifecycle_service::runs_plan_gate::{
        count_review, require_review,
    };
    require_review(state, run_id, decision, ReviewerKind::Agent)?;
    let mut stored = state.with_db(|db| load_run(db, run_id)?.ok_or(ApiError::NotFound))?;
    stored.run.record_review(decision);
    stored.run.review_note = empty_to_none(note);
    state.with_db(|db| save_run(db, &stored))?;
    count_review(decision, ReviewerKind::Agent);
    Ok(stored.run)
}

/// Applies the one-time local-agent result to a Run (no per-user access check).
///
/// Loads, checks, applies, and saves under one row lock so concurrent submits
/// cannot both succeed and a concurrent stop cannot be overwritten.
pub(crate) fn submit_run_result_state(
    state: &AppState,
    run_id: &str,
    request: SubmitRunResultRequest,
) -> Result<Run, ApiError> {
    let (run, cleared_pass) = state.with_db(|db| {
        db.batch_execute("BEGIN")?;
        let outcome = submit_locked(db, run_id, request);
        db.batch_execute(if outcome.is_ok() { "COMMIT" } else { "ROLLBACK" })?;
        outcome
    })?;
    if cleared_pass {
        tracing::info!(run_id = %run.id, "cleared an earlier pass: the Run had no result");
    }
    Ok(run)
}

/// Locks, loads, applies, and saves the result inside an open transaction.
/// Also returns whether the Run had a pass before the result cleared it.
fn submit_locked(
    db: &mut postgres::Client,
    run_id: &str,
    request: SubmitRunResultRequest,
) -> Result<(Run, bool), ApiError> {
    db.query("SELECT 1 FROM runs WHERE id = $1 FOR UPDATE", &[&run_id])?;
    let mut stored = load_run(db, run_id)?.ok_or(ApiError::NotFound)?;
    let required = load_requirements(db, &stored.run.flow_id)?;
    check_requirements(&request.steps, &required)?;
    let passed = request.steps.iter().any(|step| step.status == StepStatus::Passed);
    if passed && strength(&request.steps) != "strong" {
        if let Some(kind) = rule_covering(db, &stored.run.flow_id)? {
            return Err(refusal(&kind));
        }
    }
    let cleared = stored.run.clear_unfinished_pass();
    apply_run_result(&mut stored.run, request)?;
    save_run(db, &stored)?;
    Ok((stored.run, cleared))
}

/// Applies a review update under a row lock so a concurrent submit result is not reverted.
pub(crate) fn update_run_locked(
    db: &mut postgres::Client,
    run_id: &str,
    request: UpdateRunRequest,
) -> Result<Run, ApiError> {
    db.batch_execute("BEGIN")?;
    let outcome = (|| {
        db.query("SELECT 1 FROM runs WHERE id = $1 FOR UPDATE", &[&run_id])?;
        let mut stored = load_run(db, run_id)?.ok_or(ApiError::NotFound)?;
        apply_update(&mut stored.run, request);
        save_run(db, &stored)?;
        Ok(stored.run)
    })();
    db.batch_execute(if outcome.is_ok() { "COMMIT" } else { "ROLLBACK" })?;
    outcome
}
