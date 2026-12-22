use std::sync::Arc;

use axum::{
    extract::{Path, State},
    http::HeaderMap,
    Json,
};
use super::effects::{draft_flow, record_rule};
use super::offers::kind_name;
use super::store;
use crate::modules::api::service::flows_route_service::access_policy::SystemAction;
use crate::modules::api::service::miss_cause::{ImprovementKind, ImprovementState};
use crate::modules::api::service::miss_types::MissReport;
use crate::modules::api::service::{normalized_system_id, require_system_action, ApiError, AppState};

/// Applies the action once: drafts a Flow or records a rule, then marks it applied.
pub(super) fn apply(
    state: &AppState,
    system_id: &str,
    miss_id: &str,
    action_id: &str,
) -> Result<MissReport, ApiError> {
    let mut report = store::load(state, system_id, miss_id)?;
    let index = report.actions.iter().position(|action| action.id == action_id);
    let index = index.ok_or(ApiError::NO_MISS_ACTION)?;
    let (kind, detail) = (report.actions[index].kind, report.actions[index].detail.clone());
    if report.actions[index].state == ImprovementState::Offered {
        if kind == ImprovementKind::AddFlow {
            let flow_id = draft_flow(state, &report)?;
            report.actions[index].detail = format!("{detail} Flow {flow_id} drafted.");
        } else {
            record_rule(state, &report, kind_name(kind), &detail)?;
        }
        report.actions[index].state = ImprovementState::Applied;
        store::save(state, &report)?;
    }
    Ok(report)
}

/// Applies one offered improvement to the System: a draft Flow, or a recorded rule.
#[utoipa::path(
    post,
    path = "/api/v1/systems/{system_id}/miss-reviews/{miss_id}/actions/{action_id}/apply",
    params(
        ("system_id" = String, Path, description = "Persisted System identifier"),
        ("miss_id" = String, Path, description = "Miss report identifier"),
        ("action_id" = String, Path, description = "Improvement id inside the report")
    ),
    responses(
        (status = 200, description = "The report with the action applied", body = MissReport),
        (status = 403, description = "No edit access to the System"),
        (status = 404, description = "Report or action not found")
    )
)]
pub(crate) async fn apply_miss_action(
    State(state): State<Arc<AppState>>,
    Path((system_id, miss_id, action_id)): Path<(String, String, String)>,
    headers: HeaderMap,
) -> Result<Json<MissReport>, ApiError> {
    let system_id = normalized_system_id(&system_id)?;
    require_system_action(&state, &headers, &system_id, SystemAction::EditFlow).await?;
    Ok(Json(apply(&state, &system_id, &miss_id, &action_id)?))
}
