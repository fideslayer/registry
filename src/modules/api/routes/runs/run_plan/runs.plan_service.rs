use std::collections::HashMap;

use axum::http::HeaderMap;

use super::runs_plan_store::save_plan;
use crate::modules::api::service::{
    load_flow, now_iso, required_flow_system_id, ApiError, AppState, RunPlan, SetRunPlanRequest,
};
use crate::modules::api::service::flows_route_service::access_policy::SystemAction;
use crate::modules::api::service::runs_lifecycle_authorized_access::load_authorized_run;

/// Saves the plan of a Run that has no result yet. Covering Flows must belong to the Run's System.
pub(crate) async fn set_run_plan(
    state: &std::sync::Arc<AppState>,
    headers: &HeaderMap,
    run_id: String,
    request: SetRunPlanRequest,
) -> Result<RunPlan, ApiError> {
    let stored = load_authorized_run(state, headers, &run_id, SystemAction::TriggerRun).await?;
    if stored.run.steps.is_some() {
        return Err(ApiError::Conflict("this Run already has a result".to_string()));
    }
    let names = state.with_db(|db| {
        let own = load_flow(db, &stored.run.flow_id)?.ok_or(ApiError::NotFound)?;
        let system = required_flow_system_id(&own)?.to_string();
        let mut names = HashMap::new();
        for id in request.areas.iter().filter_map(|area| area.flow_id.as_deref()) {
            let flow = load_flow(db, id)?;
            if let Some(flow) = flow.filter(|flow| flow.system_id.as_deref() == Some(&system)) {
                names.insert(id.to_string(), flow.name);
            }
        }
        Ok(names)
    })?;
    let now = now_iso();
    let plan = super::runs_plan_build::build_plan(request, &names, &now)?;
    state.with_db(|db| save_plan(db, &run_id, &plan, &now))?;
    // A new plan changes coverage, so the commit's validation check must follow it.
    crate::modules::api::service::github_app_checks::publish_pr_check(state, &run_id);
    Ok(plan)
}
