use axum::http::HeaderMap;
use serde_json::json;

use super::runs_plan_area::{accept, area_mut, not_applicable, record_draft};
use super::runs_plan_store::{load_plan, save_plan};
use crate::modules::api::service::flows_create_service::flow_for_create_request;
use crate::modules::api::service::flows_route_service::access_policy::SystemAction;
use crate::modules::api::service::runs_lifecycle_authorized_access::load_authorized_run;
use crate::modules::api::service::{
    load_flow, now_iso, required_flow_system_id, save_flow, ApiError, AppState, CreateFlowRequest,
    DraftAreaFlowRequest, PlanArea, PlanAreaNotApplicableRequest,
};

/// One change of an area, applied under authorization.
pub(crate) enum AreaChange {
    /// The agent drafts a Flow.
    Draft(DraftAreaFlowRequest),
    /// A person accepts the drafted Flow.
    Accept,
    /// No check applies.
    NotApplicable(PlanAreaNotApplicableRequest),
}

/// Applies one change to one area of the saved plan and returns the area.
pub(crate) async fn change_area(
    state: &std::sync::Arc<AppState>,
    headers: &HeaderMap,
    run_id: &str,
    area_id: &str,
    change: AreaChange,
) -> Result<PlanArea, ApiError> {
    let action = if matches!(change, AreaChange::Draft(_)) {
        SystemAction::CreateFlow
    } else {
        SystemAction::EditFlow
    };
    let stored = load_authorized_run(state, headers, run_id, action).await?;
    let mut plan = state
        .with_db(|db| load_plan(db, run_id))?
        .ok_or_else(|| ApiError::Conflict("the Run has no saved plan".to_string()))?;
    let area = area_mut(&mut plan, area_id)?;
    match change {
        AreaChange::Draft(request) => {
            let system = state.with_db(|db| {
                let own = load_flow(db, &stored.run.flow_id)?.ok_or(ApiError::NotFound)?;
                required_flow_system_id(&own).map(str::to_string)
            })?;
            let tags = serde_json::to_value(area.kind)?;
            let body = json!({"name": request.name, "instructions": request.instructions, "tags": [tags]});
            let create: CreateFlowRequest = serde_json::from_value(body)?;
            let id = uuid::Uuid::new_v4().to_string();
            let flow = flow_for_create_request(create, system, id.clone(), now_iso())?;
            record_draft(area, id, flow.name.clone())?;
            state.with_db(|db| save_flow(db, &flow))?;
        }
        AreaChange::Accept => accept(area)?,
        AreaChange::NotApplicable(request) => not_applicable(area, &request.reason)?,
    }
    let area = area.clone();
    state.with_db(|db| save_plan(db, run_id, &plan, &now_iso()))?;
    // A plan change can move coverage, so the commit's validation check must follow it.
    crate::modules::api::service::github_app_checks::publish_pr_check(state, run_id);
    Ok(area)
}
