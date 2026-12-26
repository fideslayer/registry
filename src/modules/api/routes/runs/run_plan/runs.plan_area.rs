use super::runs_plan_gate::{lacks_visual, visual_missing};
use crate::modules::api::service::{
    ApiError, PlanArea, PlanDecision, ProposedFlow, ProposedFlowState, RunPlan,
};

/// Finds one area of the plan.
pub(crate) fn area_mut<'plan>(
    plan: &'plan mut RunPlan,
    id: &str,
) -> Result<&'plan mut PlanArea, ApiError> {
    plan.areas.iter_mut().find(|area| area.id == id).ok_or(ApiError::NotFound)
}

/// Records the Flow the agent drafted for an uncovered area.
pub(crate) fn record_draft(area: &mut PlanArea, flow_id: String, name: String) -> Result<(), ApiError> {
    if area.decision != PlanDecision::Uncovered {
        return Err(ApiError::Conflict("only an uncovered area takes a draft Flow".to_string()));
    }
    if area.proposed_flow.as_ref().is_some_and(|draft| draft.state == ProposedFlowState::Draft) {
        return Err(ApiError::Conflict("the area already has a draft Flow".to_string()));
    }
    area.proposed_flow = Some(ProposedFlow { flow_id, name, state: ProposedFlowState::Draft });
    Ok(())
}

/// Accepts the drafted Flow: the area becomes covered by it.
pub(crate) fn accept(area: &mut PlanArea) -> Result<(), ApiError> {
    let draft = match &mut area.proposed_flow {
        Some(draft) if draft.state == ProposedFlowState::Draft => draft,
        _ => return Err(ApiError::Conflict("the area has no draft Flow to accept".to_string())),
    };
    if lacks_visual(area.kind, &area.artifacts) {
        return Err(visual_missing(&area.title));
    }
    draft.state = ProposedFlowState::Accepted;
    area.flow_id = Some(draft.flow_id.clone());
    area.flow_name = Some(draft.name.clone());
    area.decision = PlanDecision::Covered;
    Ok(())
}

/// Records that no check applies to an uncovered area.
pub(crate) fn not_applicable(area: &mut PlanArea, reason: &str) -> Result<(), ApiError> {
    if area.decision != PlanDecision::Uncovered || reason.trim().is_empty() {
        return Err(ApiError::BadRequest(
            "only an uncovered area takes a not-applicable record, and it needs a reason".to_string(),
        ));
    }
    area.decision = PlanDecision::NotApplicable;
    area.not_applicable_reason = Some(reason.trim().to_string());
    Ok(())
}
