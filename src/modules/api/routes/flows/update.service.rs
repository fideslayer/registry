use axum::http::HeaderMap;

use super::{
    load_flow, load_reports, now_iso, require_system_action, save_flow, ApiError, AppState, Flow,
    UpdateFlowRequest, Uuid,
};
use crate::modules::api::service::flows_route_service::{
    access_policy, flowchart::validate_mermaid_flowchart, resolve_flow_reports,
};

/// Validates, authorizes, and persists an update to one Flow.
pub(crate) async fn update_flow(
    state: &AppState,
    headers: &HeaderMap,
    flow_id: &str,
    request: UpdateFlowRequest,
) -> Result<Flow, ApiError> {
    let previous = load_persisted_flow(state, flow_id)?;
    if !previous.is_active {
        return Err(ApiError::BadRequest(
            "only the active Flow version can be updated".to_string(),
        ));
    }
    let mut flow = flow_for_update_request(previous.clone(), &request)?;
    let system_id = flow.system_id.as_deref().ok_or(ApiError::NotFound)?;
    require_system_action(
        state,
        headers,
        system_id,
        access_policy::SystemAction::EditFlow,
    )
    .await?;
    let reports = state.with_db(load_reports)?;
    if previous.root_id.is_empty() && flow.manual_report_ids.is_empty() {
        flow.manual_report_ids.clone_from(&flow.report_ids);
    }
    let (report_ids, report_snapshots) =
        resolve_flow_reports(&flow.skill, &flow.manual_report_ids, system_id, &reports)?;
    flow.report_ids = report_ids;
    flow.report_snapshots = report_snapshots;
    flow.id = Uuid::new_v4().to_string();
    flow.root_id = if previous.root_id.is_empty() {
        previous.id.clone()
    } else {
        previous.root_id.clone()
    };
    flow.version = previous.version.saturating_add(1);
    flow.supersedes_id = Some(previous.id.clone());
    flow.is_active = true;
    flow.created_at = now_iso();

    let mut superseded = previous;
    superseded.is_active = false;
    if superseded.root_id.is_empty() {
        superseded.root_id.clone_from(&flow.root_id);
    }
    state.with_db(|db| {
        save_flow(db, &superseded)?;
        save_flow(db, &flow)
    })?;
    Ok(flow)
}

/// Performs the `load_persisted_flow` internal operation.
fn load_persisted_flow(state: &AppState, flow_id: &str) -> Result<Flow, ApiError> {
    state.with_db(|db| load_flow(db, flow_id)?.ok_or(ApiError::NotFound))
}

/// Performs the `flow_for_update_request` internal operation.
pub(crate) fn flow_for_update_request(
    mut flow: Flow,
    request: &UpdateFlowRequest,
) -> Result<Flow, ApiError> {
    if let Some(name) = request.name.as_deref() {
        flow.name = name.to_string();
    }
    if let Some(skill) = request.skill.as_deref() {
        flow.skill = skill.to_string();
    }
    if let Some(mermaid_flowchart) = request.mermaid_flowchart.as_deref() {
        flow.mermaid_flowchart = validate_mermaid_flowchart(mermaid_flowchart)?;
    }
    if let Some(report_ids) = &request.report_ids {
        flow.manual_report_ids.clone_from(report_ids);
    }
    Ok(flow)
}

#[cfg(test)]
#[path = "update.service_tests.rs"]
mod tests;
