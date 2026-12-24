use axum::http::HeaderMap;

use super::{
    AppState, CreateRunRequest, Run, WriteOrigin, ApiError, load_flow, required_flow_system_id,
    require_system_action_origin, SystemAction, normalized_system_id, create_stored_run_for_flow,
    CreateRunOptions, record_origin, RecordType,
};

/// Creates a Run after authorizing execution, and records how the request arrived.
pub(crate) async fn create_run(
    state: &std::sync::Arc<AppState>,
    headers: &HeaderMap,
    request: CreateRunRequest,
) -> Result<(Run, WriteOrigin), ApiError> {
    let flow = state.with_db(|db| load_flow(db, &request.flow_id)?.ok_or(ApiError::NotFound))?;
    let system_id = required_flow_system_id(&flow)?;
    let (origin, subject) =
        require_system_action_origin(state, headers, system_id, SystemAction::TriggerRun).await?;
    let environment = request
        .environment
        .map(|reference| {
            normalized_system_id(reference.scoped_system_id().unwrap_or_default())?;
            if reference.scoped_system_id().unwrap_or_default() != system_id {
                return Err(ApiError::BadRequest(
                    "run environment must belong to the selected flow system".to_string(),
                ));
            }
            Ok(reference)
        })
        .transpose()?;
    let stored = create_stored_run_for_flow(state, &flow, CreateRunOptions {
        environment,
        github: None,
    }).await?;
    record_origin(state, RecordType::Run, &stored.run.id, &subject, &origin, &stored.run.created_at)?;
    Ok((stored.run, origin))
}
