use super::runs_plan_gate::{lacks_visual, visual_missing};
use std::collections::{HashMap, HashSet};

use crate::modules::api::service::{
    ApiError, PlanArea, PlanAreaInput, PlanDecision, PlanStatus, RunPlan, SetRunPlanRequest,
};

/// Builds the plan to save. `flow_names` maps each allowed Flow id to its name.
pub(crate) fn build_plan(
    request: SetRunPlanRequest,
    flow_names: &HashMap<String, String>,
    now: &str,
) -> Result<RunPlan, ApiError> {
    if request.areas.is_empty() {
        return Err(bad("a plan needs at least one changed area"));
    }
    let mut seen = HashSet::new();
    let mut areas = Vec::new();
    for (index, input) in request.areas.into_iter().enumerate() {
        areas.push(build_area(index, input, flow_names, &mut seen)?);
    }
    Ok(RunPlan {
        status: PlanStatus::Approved,
        approved_by_kind: Some("agent".to_string()),
        created_at: now.to_string(),
        areas,
    })
}

/// Checks one area and maps it to its decision.
fn build_area(
    index: usize,
    input: PlanAreaInput,
    flow_names: &HashMap<String, String>,
    seen: &mut HashSet<String>,
) -> Result<PlanArea, ApiError> {
    let title = input.title.trim().to_string();
    if title.is_empty() || input.files.is_empty() {
        return Err(bad("every area needs a title and at least one file"));
    }
    for file in &input.files {
        if file.trim().is_empty() || !seen.insert(file.clone()) {
            return Err(bad(&format!("file `{file}` is blank or listed in two areas")));
        }
    }
    let flow_name = match &input.flow_id {
        Some(id) => Some(flow_names.get(id).cloned().ok_or_else(|| {
            bad(&format!("flow `{id}` does not exist in the System of this Run"))
        })?),
        None => None,
    };
    let decision = if flow_name.is_some() { PlanDecision::Covered } else { PlanDecision::Uncovered };
    let mut artifacts = input.artifacts;
    for item in &mut artifacts {
        item.step_key = item.step_key.trim().to_string();
        item.title = item.title.trim().to_string();
        if item.step_key.is_empty()
            || item.title.is_empty()
            || item.title.chars().count() > 200
            || item.title.chars().any(char::is_control)
        {
            return Err(bad("every planned artifact needs a step_key and a title of 1 to 200 printable characters"));
        }
    }
    if decision == PlanDecision::Covered && lacks_visual(input.kind, &artifacts) {
        return Err(visual_missing(&title));
    }
    Ok(PlanArea {
        id: format!("area-{}", index + 1),
        kind: input.kind,
        title,
        files: input.files,
        flow_id: input.flow_id,
        flow_name,
        decision,
        not_applicable_reason: None,
        proposed_flow: None,
        artifacts,
    })
}

/// Builds a 400 error.
fn bad(message: &str) -> ApiError {
    ApiError::BadRequest(message.to_string())
}
