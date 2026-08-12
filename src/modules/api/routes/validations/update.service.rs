use axum::http::HeaderMap;

use super::{
    delete_persisted_validation, load_flow, load_runs, load_validation, require_system_action,
    required_flow_system_id, save_validation, validation_status, ApiError, AppState, Flow,
    UpdateValidationRequest, Validation,
};
use crate::modules::api::service::flows_route_service::access_policy::SystemAction;
use crate::modules::api::service::validations_shared::normalize_ids;

#[cfg(test)]
#[path = "update.service_tests.rs"]
mod tests;

/// Loads one validation with current projected status and synthesis.
pub(crate) async fn get_validation(
    state: &AppState,
    headers: &HeaderMap,
    validation_id: &str,
) -> Result<Validation, ApiError> {
    let mut validation =
        load_authorized_validation(state, headers, validation_id, SystemAction::ViewSystem).await?;
    hydrate_validation(state, &mut validation)?;
    Ok(validation)
}

/// Updates only the validation fields that remain semantically safe for attached runs.
pub(crate) async fn update_validation(
    state: &AppState,
    headers: &HeaderMap,
    validation_id: &str,
    request: UpdateValidationRequest,
) -> Result<Validation, ApiError> {
    let validation =
        load_authorized_validation(state, headers, validation_id, SystemAction::TriggerRun).await?;
    let mut validation = validation_for_update_request(validation, request)?;
    authorize_validation_flows(
        state,
        headers,
        &validation.flow_ids,
        SystemAction::TriggerRun,
    )
    .await?;
    hydrate_validation(state, &mut validation)?;
    let mut db = state.lock_db()?;
    save_validation(&mut db, &validation)?;
    Ok(validation)
}

/// Deletes one validation after authorization for all owning systems.
pub(crate) async fn delete_validation(
    state: &AppState,
    headers: &HeaderMap,
    validation_id: &str,
) -> Result<bool, ApiError> {
    let _ =
        load_authorized_validation(state, headers, validation_id, SystemAction::TriggerRun).await?;
    let mut db = state.lock_db()?;
    delete_persisted_validation(&mut db, validation_id)
}

async fn load_authorized_validation(
    state: &AppState,
    headers: &HeaderMap,
    validation_id: &str,
    action: SystemAction,
) -> Result<Validation, ApiError> {
    let validation = {
        let mut db = state.lock_db()?;
        load_validation(&mut db, validation_id)?.ok_or(ApiError::NotFound)?
    };
    authorize_validation_flows(state, headers, &validation.flow_ids, action).await?;
    Ok(validation)
}

async fn authorize_validation_flows(
    state: &AppState,
    headers: &HeaderMap,
    flow_ids: &[String],
    action: SystemAction,
) -> Result<(), ApiError> {
    for system_id in validation_system_ids(state, flow_ids)? {
        require_system_action(state, headers, &system_id, action).await?;
    }
    Ok(())
}

fn validation_system_ids(state: &AppState, flow_ids: &[String]) -> Result<Vec<String>, ApiError> {
    let flows = load_validation_flows(state, flow_ids)?;
    let mut system_ids = Vec::new();
    for flow in flows {
        let system_id = required_flow_system_id(&flow)?.to_string();
        if !system_ids.contains(&system_id) {
            system_ids.push(system_id);
        }
    }
    Ok(system_ids)
}

fn load_validation_flows(state: &AppState, flow_ids: &[String]) -> Result<Vec<Flow>, ApiError> {
    let mut db = state.lock_db()?;
    load_validation_flows_from_db(&mut db, flow_ids)
}

fn hydrate_validation(state: &AppState, validation: &mut Validation) -> Result<(), ApiError> {
    let mut db = state.lock_db()?;
    let runs = load_runs(&mut db)?;
    let flows = load_validation_flows_from_db(&mut db, &validation.flow_ids)?;
    drop(db);
    validation.status = validation_status(validation, &runs);
    validation.synthesis = super::validation_synthesis(validation, &runs, &flows);
    Ok(())
}

fn load_validation_flows_from_db(
    db: &mut postgres::Client,
    flow_ids: &[String],
) -> Result<Vec<Flow>, ApiError> {
    let mut flows = Vec::new();
    for flow_id in flow_ids {
        let flow = load_flow(db, flow_id)?
            .ok_or_else(|| ApiError::BadRequest(format!("flow '{flow_id}' is not configured")))?;
        flows.push(flow);
    }
    Ok(flows)
}

pub(crate) fn validation_for_update_request(
    mut validation: Validation,
    request: UpdateValidationRequest,
) -> Result<Validation, ApiError> {
    let environment_key = request.environment_key.trim().to_string();
    if environment_key.is_empty() {
        return Err(ApiError::BadRequest(
            "validation requires a system environment".to_string(),
        ));
    }
    let flow_ids = normalize_ids(request.flow_ids, "validation requires at least one flow")?;
    if !validation.run_ids.is_empty()
        && (validation.environment_key != environment_key || validation.flow_ids != flow_ids)
    {
        return Err(ApiError::BadRequest(
            "validation flow_ids and environment_key cannot change after runs are attached"
                .to_string(),
        ));
    }
    validation.change_context = request.change_context;
    validation.environment_key = environment_key;
    validation.flow_ids = flow_ids;
    validation.updated_at = super::now_iso();
    Ok(validation)
}
