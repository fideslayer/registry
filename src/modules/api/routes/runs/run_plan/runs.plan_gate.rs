use super::runs_plan_store::load_plan;
use crate::modules::api::action_origin::RecordType;
use crate::modules::api::action_origin_actor_read::load_record_actor;
use crate::modules::api::service::{
    load_run, ApiError, AppState, ChangeKind, PlannedArtifact, PlannedArtifactKind, ReviewDecision,
    ReviewerKind, Run, RunPlan,
};

/// The reviewer kind a credential proves: a person only with a browser session.
pub(crate) fn reviewer_of(origin: &crate::modules::api::action_origin::WriteOrigin) -> ReviewerKind {
    if origin.credential_type == "session" {
        ReviewerKind::Human
    } else {
        ReviewerKind::Agent
    }
}

/// Rejects a pass or exception review that the rules do not allow.
///
/// A Run needs a saved plan. An agent may approve a Run that an agent started only when every
/// planned area is covered or waived and the evidence is not weaker; otherwise a person must.
pub(crate) fn require_review(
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
    if decision == ReviewDecision::Pass && run.run.evidence_strength.as_deref() == Some("none") {
        return Err(ApiError::Conflict(
            "a Run whose passed steps have no evidence cannot be reviewed pass".to_string(),
        ));
    }
    if run.run.evidence_strength.as_deref() != Some("strong") {
        let covering = state.with_db(|db| super::evidence_rule::rule_covering(db, &run.run.flow_id))?;
        if let Some(kind) = covering {
            return Err(super::evidence_rule::refusal(&kind));
        }
    }
    if reviewer == ReviewerKind::Human {
        return Ok(());
    }
    let started = state.with_db(|db| load_record_actor(db, RecordType::Run, run_id))?;
    if started.is_some_and(|actor| actor.via == Some("agent")) && !agent_may_approve(&plan, &run.run) {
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
    covered && run.evidence_strength.as_deref().is_some_and(|strength| !matches!(strength, "weaker" | "none"))
}

/// True when a covered area of this kind must plan a screenshot or a video.
pub(crate) fn lacks_visual(kind: ChangeKind, artifacts: &[PlannedArtifact]) -> bool {
    matches!(kind, ChangeKind::LookUi | ChangeKind::Email)
        && !artifacts.iter().any(|item| {
            matches!(item.kind, PlannedArtifactKind::Screenshot | PlannedArtifactKind::Video)
        })
}

/// The refusal for a covered UI or email area without a planned screenshot or video.
pub(crate) fn visual_missing(title: &str) -> ApiError {
    ApiError::BadRequest(format!(
        "area `{title}` is look_ui or email and needs a planned visual artifact: add to the area \
         \"artifacts\": [{{\"step_key\": \"<step>\", \"kind\": \"video\" or \"screenshot\", \
         \"title\": \"<what it shows>\"}}] and save the plan again with set_run_plan"
    ))
}
