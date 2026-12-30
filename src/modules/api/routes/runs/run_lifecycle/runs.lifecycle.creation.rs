use axum::http::HeaderMap;

use super::{
    create_stored_run_for_flow, load_flow, normalized_system_id, required_flow_system_id, ApiError,
    AppState, CreateRunForFlowRequest, CreateRunOptions, Run,
};
use crate::modules::api::service::{
    flows_route_service::access_policy::SystemAction, require_system_action,
};

/// Authorizes and creates a manual run for a Flow.
pub(crate) async fn create_manual_run_for_flow(
    state: &std::sync::Arc<AppState>,
    headers: &HeaderMap,
    flow_id: String,
    request: Option<CreateRunForFlowRequest>,
) -> Result<Run, ApiError> {
    let flow = state.with_db(|db| load_flow(db, &flow_id)?.ok_or(ApiError::NotFound))?;
    let system_id = required_flow_system_id(&flow)?;
    let github = request.as_ref().and_then(|request| request.github.clone());
    let environment = request
        .and_then(|request| request.environment)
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
    require_system_action(state, headers, system_id, SystemAction::TriggerRun).await?;
    if let Some(github) = &github {
        github.validate()?;
    }

    let stored = create_stored_run_for_flow(
        state,
        &flow,
        CreateRunOptions {
            environment,
            github,
        },
    )
    .await?;
    Ok(stored.run)
}
