use axum::{extract::Path, http::HeaderMap};

use super::{load_flow, require_system_action, ApiError, AppState, Arc, Json, State};
use super::{EvidenceRequirement, evidence_requirements_store as store};
use crate::modules::api::service::flows_route_service::access_policy::SystemAction;

/// Loads a Flow and authorizes the action against its owning System.
async fn authorize(
    state: &AppState,
    headers: &HeaderMap,
    flow_id: &str,
    action: SystemAction,
) -> Result<(), ApiError> {
    let flow = state.with_db(|db| load_flow(db, flow_id)?.ok_or(ApiError::NotFound))?;
    let system_id = flow.system_id.as_deref().ok_or(ApiError::NotFound)?;
    require_system_action(state, headers, system_id, action).await
}

/// Lists the evidence kinds a Flow requires per step.
#[utoipa::path(
    get,
    path = "/api/v1/flows/{flow_id}/evidence-requirements",
    tag = "flows",
    params(("flow_id" = String, Path, description = "Persisted Flow identifier")),
    responses(
        (status = 200, description = "Evidence the Flow requires per step", body = Vec<EvidenceRequirement>),
        (status = 404, description = "Flow not found")
    )
)]
pub(crate) async fn get_flow_evidence_requirements(
    State(state): State<Arc<AppState>>,
    Path(flow_id): Path<String>,
    headers: HeaderMap,
) -> Result<Json<Vec<EvidenceRequirement>>, ApiError> {
    authorize(&state, &headers, &flow_id, SystemAction::ViewSystem).await?;
    Ok(Json(state.with_db(|db| store::load_requirements(db, &flow_id))?))
}

/// Replaces the evidence kinds a Flow requires per step. A step without its kind cannot pass.
#[utoipa::path(
    put,
    path = "/api/v1/flows/{flow_id}/evidence-requirements",
    tag = "flows",
    params(("flow_id" = String, Path, description = "Persisted Flow identifier")),
    request_body = Vec<EvidenceRequirement>,
    responses(
        (status = 200, description = "Stored requirements", body = Vec<EvidenceRequirement>),
        (status = 400, description = "A step key is blank"),
        (status = 404, description = "Flow not found")
    )
)]
pub(crate) async fn put_flow_evidence_requirements(
    State(state): State<Arc<AppState>>,
    Path(flow_id): Path<String>,
    headers: HeaderMap,
    Json(requirements): Json<Vec<EvidenceRequirement>>,
) -> Result<Json<Vec<EvidenceRequirement>>, ApiError> {
    if requirements.iter().any(|item| item.step_key.trim().is_empty()) {
        return Err(ApiError::BadRequest("step_key must not be blank".to_string()));
    }
    authorize(&state, &headers, &flow_id, SystemAction::EditFlow).await?;
    state.with_db(|db| store::replace_requirements(db, &flow_id, &requirements))?;
    Ok(Json(state.with_db(|db| store::load_requirements(db, &flow_id))?))
}
