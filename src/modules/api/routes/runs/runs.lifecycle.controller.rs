use axum::body::Bytes;
use axum::http::HeaderMap;

use super::{
    create_run_for_flow, empty_to_none, load_flow, load_run, now_iso, require_system_action,
    required_flow_system_id, save_run, ApiError, AppState, Arc, AxumPath, CreateRunOptions, Json,
    ReviewRequest, Run, RunStatus, RunTrigger, StartRunRequest, State, StopRequest, Value,
};
use crate::modules::api::service::flows_route_service::access_policy::SystemAction;

/// Start run operation for the product API server.
pub(crate) async fn start_run(
    State(state): State<Arc<AppState>>,
    AxumPath(flow_id): AxumPath<String>,
    headers: HeaderMap,
    body: Bytes,
) -> Result<Json<Run>, ApiError> {
    let flow = {
        let mut db = state.lock_db()?;
        load_flow(&mut db, &flow_id)?.ok_or(ApiError::NotFound)?
    };
    let request = if body.is_empty() {
        None
    } else {
        Some(
            serde_json::from_slice::<StartRunRequest>(&body)
                .map_err(|error| ApiError::BadRequest(format!("invalid start request: {error}")))?,
        )
    };
    let environment_key = request.and_then(|request| empty_to_none(request.environment_key));
    let system_id = required_flow_system_id(&flow)?;
    require_system_action(&state, &headers, system_id, SystemAction::TriggerRun).await?;

    let stored = create_run_for_flow(
        &state,
        &flow,
        CreateRunOptions {
            trigger: RunTrigger::Manual,
            schedule_id: None,
            scheduled_for: None,
            environment_key,
        },
    )
    .await?;
    Ok(Json(stored.run))
}

/// Stop run operation for the product API server.
pub(crate) async fn stop_run(
    State(state): State<Arc<AppState>>,
    AxumPath(run_id): AxumPath<String>,
    headers: HeaderMap,
    Json(_request): Json<StopRequest>,
) -> Result<Json<Run>, ApiError> {
    let mut stored = {
        let mut db = state.lock_db()?;
        load_run(&mut db, &run_id)?.ok_or(ApiError::NotFound)?
    };
    require_run_action(
        &state,
        &headers,
        &stored.run.flow_id,
        SystemAction::TriggerRun,
    )
    .await?;

    match state
        .client
        .post(format!("{}/stop", state.settings.manager_base_url))
        .json(&serde_json::json!({}))
        .send()
        .await
    {
        Ok(response) if response.status().is_success() => {
            let body: Value = response.json().await?;
            let result = body.get("result").cloned();
            stored.manager_current = None;
            stored.manager_last_result = result;
            stored.run.status = RunStatus::Stopped;
            stored.run.finished_at.get_or_insert_with(now_iso);
        }
        Ok(response) => {
            stored.run.status = RunStatus::Stopped;
            stored.run.report = Some(format!("manager stop failed: HTTP {}", response.status()));
            stored.run.finished_at.get_or_insert_with(now_iso);
        }
        Err(error) => {
            stored.run.status = RunStatus::Stopped;
            stored.run.report = Some(format!("manager stop failed: {error}"));
            stored.run.finished_at.get_or_insert_with(now_iso);
        }
    }

    let mut db = state.lock_db()?;
    save_run(&mut db, &stored)?;
    Ok(Json(stored.run))
}

async fn require_run_action(
    state: &AppState,
    headers: &HeaderMap,
    flow_id: &str,
    action: SystemAction,
) -> Result<(), ApiError> {
    let flow = {
        let mut db = state.lock_db()?;
        load_flow(&mut db, flow_id)?.ok_or(ApiError::NotFound)?
    };
    require_system_action(state, headers, required_flow_system_id(&flow)?, action).await
}

/// Review run operation for the product API server.
pub(crate) async fn review_run(
    State(state): State<Arc<AppState>>,
    AxumPath(run_id): AxumPath<String>,
    headers: HeaderMap,
    Json(request): Json<ReviewRequest>,
) -> Result<Json<Run>, ApiError> {
    let mut stored = {
        let mut db = state.lock_db()?;
        load_run(&mut db, &run_id)?.ok_or(ApiError::NotFound)?
    };
    require_run_action(
        &state,
        &headers,
        &stored.run.flow_id,
        SystemAction::ViewReport,
    )
    .await?;
    stored.run.review_decision = Some(request.decision);
    stored.run.review_note = empty_to_none(request.note);
    stored.run.reviewed_at = Some(now_iso());

    let mut db = state.lock_db()?;
    save_run(&mut db, &stored)?;
    Ok(Json(stored.run))
}

/// Archive run operation for the product API server.
pub(crate) async fn archive_run(
    State(state): State<Arc<AppState>>,
    AxumPath(run_id): AxumPath<String>,
    headers: HeaderMap,
) -> Result<Json<Run>, ApiError> {
    let mut stored = {
        let mut db = state.lock_db()?;
        load_run(&mut db, &run_id)?.ok_or(ApiError::NotFound)?
    };
    require_run_action(
        &state,
        &headers,
        &stored.run.flow_id,
        SystemAction::ViewReport,
    )
    .await?;
    stored.run.archived_at.get_or_insert_with(now_iso);

    let mut db = state.lock_db()?;
    save_run(&mut db, &stored)?;
    Ok(Json(stored.run))
}

/// Unarchive run operation for the product API server.
pub(crate) async fn unarchive_run(
    State(state): State<Arc<AppState>>,
    AxumPath(run_id): AxumPath<String>,
    headers: HeaderMap,
) -> Result<Json<Run>, ApiError> {
    let mut stored = {
        let mut db = state.lock_db()?;
        load_run(&mut db, &run_id)?.ok_or(ApiError::NotFound)?
    };
    require_run_action(
        &state,
        &headers,
        &stored.run.flow_id,
        SystemAction::ViewReport,
    )
    .await?;
    stored.run.archived_at = None;

    let mut db = state.lock_db()?;
    save_run(&mut db, &stored)?;
    Ok(Json(stored.run))
}
