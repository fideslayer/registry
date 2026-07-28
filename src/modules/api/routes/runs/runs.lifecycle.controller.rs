use super::{
    adapter_trace_context, adapter_trace_id, adapter_traceparent, empty_to_none, load_flow,
    load_run, now_iso, save_run, startup_task, ApiError, AppState, Arc, AxumPath, Json,
    ReviewRequest, Run, RunStatus, State, StopRequest, StoredRun, Uuid, Value,
};

use crate::modules::api::service::runs_status::{merge_from_manager, status_from_current};

/// Start run operation for the product API server.
pub(crate) async fn start_run(
    State(state): State<Arc<AppState>>,
    AxumPath(flow_id): AxumPath<String>,
) -> Result<Json<Run>, ApiError> {
    let flow = {
        let db = state.lock_db()?;
        load_flow(&db, &flow_id)?.ok_or(ApiError::NotFound)?
    };

    let mut stored = StoredRun {
        run: Run {
            id: Uuid::new_v4().to_string(),
            flow_id: flow.id.clone(),
            status: RunStatus::Running,
            confidence: None,
            agent_result: None,
            agent_summary: None,
            report: None,
            report_answers: None,
            blocked_bucket: None,
            review_decision: None,
            review_note: None,
            created_at: now_iso(),
            finished_at: None,
            reviewed_at: None,
            archived_at: None,
        },
        manager_current: None,
        manager_last_result: None,
        manager_langsmith: None,
        trace_id: None,
        traceparent: None,
        harness_job_id: None,
        child_results: None,
    };
    stored.trace_id = Some(adapter_trace_id(&stored.run.id));
    stored.traceparent = Some(adapter_traceparent(&stored.run.id));

    {
        let db = state.lock_db()?;
        save_run(&db, &stored)?;
    };

    let run_prefix = stored.run.id.chars().take(8).collect::<String>();
    let langsmith_metadata = serde_json::json!({
        "startup_run_id": stored.run.id,
        "startup_flow_id": flow.id,
        "startup_trace_id": stored.trace_id,
    });
    let trace_context = adapter_trace_context(&flow, &stored.run);
    let manager_start = serde_json::json!({
        "name": format!("startup-run-{run_prefix}"),
        "env": {
            "BRIDGE_STARTUP_TASK_JSON": serde_json::to_string(&startup_task(&flow, &stored.run))?,
            "BRIDGE_TRACE_CONTEXT_JSON": trace_context.to_string(),
            "OTEL_TRACE_CONTEXT": trace_context.to_string(),
            "LANGSMITH_METADATA": langsmith_metadata.to_string(),
            "LANGSMITH_PI_METADATA": langsmith_metadata.to_string()
        }
    });

    match state
        .client
        .post(format!("{}/start", state.settings.manager_base_url))
        .json(&manager_start)
        .send()
        .await
    {
        Ok(response) if response.status().is_success() => {
            let body: Value = response.json().await?;
            stored.manager_current = body.get("current").cloned();
            let status = status_from_current(stored.manager_current.as_ref());
            merge_from_manager(&mut stored, &status);
        }
        Ok(response) => {
            stored.run.status = RunStatus::Failed;
            stored.run.report = Some(format!("manager start failed: HTTP {}", response.status()));
            stored.run.finished_at = Some(now_iso());
        }
        Err(error) => {
            stored.run.status = RunStatus::Failed;
            stored.run.report = Some(format!("manager start failed: {error}"));
            stored.run.finished_at = Some(now_iso());
        }
    }

    let db = state.lock_db()?;
    save_run(&db, &stored)?;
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
