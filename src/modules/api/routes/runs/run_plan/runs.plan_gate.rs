use std::sync::OnceLock;

use opentelemetry::{global, metrics::Counter, KeyValue};

use super::runs_plan_store::load_plan;
use crate::modules::api::action_origin::RecordType;
use crate::modules::api::action_origin_actor_read::load_record_actor;
use crate::modules::api::service::{
    load_run, ApiError, AppState, ReviewDecision, ReviewerKind, Run, RunExecutionTarget, RunPlan,
    RunStatus,
};

/// The reviewer kind a credential proves: a person only with a browser session.
pub(crate) fn reviewer_of(
    origin: &crate::modules::api::action_origin::WriteOrigin,
) -> ReviewerKind {
    if origin.credential_type == "session" {
        ReviewerKind::Human
    } else {
        ReviewerKind::Agent
    }
}

/// Counts pass and exception reviews by reviewer kind, on the global meter.
/// The counter binds the meter of its first call, so call it only after telemetry init.
fn review_counter() -> &'static Counter<u64> {
    static REVIEWS: OnceLock<Counter<u64>> = OnceLock::new();
    REVIEWS.get_or_init(|| {
        global::meter("fideslayer-registry")
            .u64_counter("registry.run.review")
            .with_description("Pass and exception reviews of Runs, by reviewer kind")
            .build()
    })
}

/// Counts an accepted pass or exception review by reviewer kind. Call it after the review is saved.
pub(crate) fn count_review(decision: ReviewDecision, reviewer: ReviewerKind) {
    if decision == ReviewDecision::Block {
        return;
    }
    let by = if reviewer == ReviewerKind::Human {
        "person"
    } else {
        "agent"
    };
    review_counter().add(1, &[KeyValue::new("reviewer", by)]);
}

/// Rejects a pass or exception review that the rules do not allow.
///
/// A Run needs a saved plan. An agent may approve a Run that an agent started only when every
/// planned area is covered or waived and the evidence is not weaker; otherwise a person must.
/// The System evidence rule binds agents only; a person's review is not refused by it.
pub(crate) fn require_review(
    state: &AppState,
    run_id: &str,
    decision: ReviewDecision,
    reviewer: ReviewerKind,
) -> Result<(), ApiError> {
    check_review(state, run_id, decision, reviewer)
}

/// The checks behind `require_review`.
fn check_review(
    state: &AppState,
    run_id: &str,
    decision: ReviewDecision,
    reviewer: ReviewerKind,
) -> Result<(), ApiError> {
    if decision == ReviewDecision::Block {
        return Ok(());
    }
    let plan = state.with_db(|db| load_plan(db, run_id))?;
    let Some(plan) = plan else {
        return Err(ApiError::Conflict(
            "a Run without a saved plan cannot be reviewed pass".to_string(),
        ));
    };
    let run = state.with_db(|db| load_run(db, run_id)?.ok_or(ApiError::NotFound))?;
    if decision == ReviewDecision::Pass
        && matches!(run.run.status, RunStatus::Ready | RunStatus::Initializing | RunStatus::Running)
    {
        // Only a ready local_agent Run accepts a submitted result.
        let local_agent = run.run.execution_target == Some(RunExecutionTarget::LocalAgent);
        return Err(match run.run.status {
            RunStatus::Ready if local_agent => ApiError::ResultNotSubmitted,
            RunStatus::Ready => ApiError::RunNotStarted,
            _ => ApiError::RunNotFinished,
        });
    }
    if decision == ReviewDecision::Pass && run.run.evidence_strength.as_deref() == Some("none") {
        return Err(ApiError::Conflict(
            "a Run whose passed steps have no evidence cannot be reviewed pass".to_string(),
        ));
    }
    if reviewer == ReviewerKind::Human {
        return Ok(());
    }
    if run.run.evidence_strength.as_deref() != Some("strong") {
        let covering =
            state.with_db(|db| super::evidence_rule::rule_covering(db, &run.run.flow_id))?;
        if let Some(kind) = covering {
            return Err(super::evidence_rule::refusal(&kind));
        }
    }
    // An unknown starter gets the strict rule too: only a recorded person starter lifts it.
    let started = state.with_db(|db| load_record_actor(db, RecordType::Run, run_id))?;
    let started_by_person = started.is_some_and(|actor| actor.via == Some("person"));
    if !started_by_person && !agent_may_approve(&plan, &run.run) {
        return Err(ApiError::Conflict(
            "person review required: the plan has an uncovered area or the evidence is weak"
                .to_string(),
        ));
    }
    Ok(())
}

/// True when coverage is complete and the evidence is not weaker or missing.
pub(crate) fn agent_may_approve(plan: &RunPlan, run: &Run) -> bool {
    let covered = plan
        .areas
        .iter()
        .all(|area| area.decision != crate::modules::api::service::PlanDecision::Uncovered);
    covered
        && run
            .evidence_strength
            .as_deref()
            .is_some_and(|strength| !matches!(strength, "weaker" | "none"))
}
