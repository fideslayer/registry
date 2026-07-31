use axum::body::Bytes;

use super::{
    create_run_for_flow, empty_to_none, load_flow, load_run, now_iso, save_run, ApiError, AppState,
    Arc, AxumPath, CreateRunOptions, Json, ReviewDecision, ReviewRequest, Run, RunStatus,
    RunTrigger, StartRunRequest, State, StopRequest, Value,
};

/// Start run operation for the product API server.
pub(crate) async fn start_run(
    State(state): State<Arc<AppState>>,
    AxumPath(flow_id): AxumPath<String>,
    body: Bytes,
) -> Result<Json<Run>, ApiError> {
    let flow = {
        let db = state.lock_db()?;
        load_flow(&db, &flow_id)?.ok_or(ApiError::NotFound)?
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
    Json(_request): Json<StopRequest>,
) -> Result<Json<Run>, ApiError> {
    let mut stored = {
        let db = state.lock_db()?;
        load_run(&db, &run_id)?.ok_or(ApiError::NotFound)?
    };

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

    let db = state.lock_db()?;
    save_run(&db, &stored)?;
    Ok(Json(stored.run))
}

/// Stop a run locally without calling the runtime manager.
pub(crate) fn stop_run_state(state: &AppState, run_id: &str) -> Result<Run, ApiError> {
    let mut stored = {
        let db = state.lock_db()?;
        load_run(&db, run_id)?.ok_or(ApiError::NotFound)?
    };
    stored.run.status = RunStatus::Stopped;
    stored.run.finished_at.get_or_insert_with(now_iso);
    let db = state.lock_db()?;
    save_run(&db, &stored)?;
    Ok(stored.run)
}

/// Review run operation for the product API server.
pub(crate) async fn review_run(
    State(state): State<Arc<AppState>>,
    AxumPath(run_id): AxumPath<String>,
    Json(request): Json<ReviewRequest>,
) -> Result<Json<Run>, ApiError> {
    let mut stored = {
        let db = state.lock_db()?;
        load_run(&db, &run_id)?.ok_or(ApiError::NotFound)?
    };
    stored.run.review_decision = Some(request.decision);
    stored.run.review_note = empty_to_none(request.note);
    stored.run.reviewed_at = Some(now_iso());

    let db = state.lock_db()?;
    save_run(&db, &stored)?;
    Ok(Json(stored.run))
}

/// Records a review decision through shared product state transitions.
pub(crate) fn review_run_state(
    state: &AppState,
    run_id: &str,
    decision: ReviewDecision,
    note: Option<String>,
) -> Result<Run, ApiError> {
    let mut stored = {
        let db = state.lock_db()?;
        load_run(&db, run_id)?.ok_or(ApiError::NotFound)?
    };
    stored.run.review_decision = Some(decision);
    stored.run.review_note = empty_to_none(note);
    stored.run.reviewed_at = Some(now_iso());
    let db = state.lock_db()?;
    save_run(&db, &stored)?;
    Ok(stored.run)
}

/// Archive run operation for the product API server.
pub(crate) async fn archive_run(
    State(state): State<Arc<AppState>>,
    AxumPath(run_id): AxumPath<String>,
) -> Result<Json<Run>, ApiError> {
    let mut stored = {
        let db = state.lock_db()?;
        load_run(&db, &run_id)?.ok_or(ApiError::NotFound)?
    };
    stored.run.archived_at.get_or_insert_with(now_iso);

    let db = state.lock_db()?;
    save_run(&db, &stored)?;
    Ok(Json(stored.run))
}

/// Unarchive run operation for the product API server.
pub(crate) async fn unarchive_run(
    State(state): State<Arc<AppState>>,
    AxumPath(run_id): AxumPath<String>,
) -> Result<Json<Run>, ApiError> {
    let mut stored = {
        let db = state.lock_db()?;
        load_run(&db, &run_id)?.ok_or(ApiError::NotFound)?
    };
    stored.run.archived_at = None;

    let db = state.lock_db()?;
    save_run(&db, &stored)?;
    Ok(Json(stored.run))
}
