use super::{
    adapter_trace_context, adapter_trace_id, adapter_traceparent, describe_report, empty_to_none,
    load_flow, load_run, load_runs, now_iso, runtime_failure, save_run, startup_task, ApiError,
    AppState, Arc, AxumPath, Json, ReviewRequest, Run, RunStatus, State, StopRequest, StoredRun,
    Uuid, Value,
};

/// List runs operation for the product API server.
pub(crate) async fn list_runs(
    State(state): State<Arc<AppState>>,
) -> Result<Json<Vec<Run>>, ApiError> {
    if let Err(err) = refresh_running_run(&state).await {
        eprintln!("failed to refresh running run: {err}");
    }
    let db = state.lock_db()?;
    Ok(Json(
        load_runs(&db)?.into_iter().map(|item| item.run).collect(),
    ))
}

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

/// Refresh running run operation for the product API server.
pub(crate) async fn refresh_running_run(state: &Arc<AppState>) -> Result<(), ApiError> {
    let running = {
        let db = state.lock_db()?;
        load_runs(&db)?.into_iter().find(|item| {
            matches!(
                item.run.status,
                RunStatus::Running | RunStatus::Initializing
            )
        })
    };
    let Some(mut stored) = running else {
        return Ok(());
    };

    let response = state
        .client
        .get(format!("{}/status", state.settings.manager_base_url))
        .send()
        .await?;
    if !response.status().is_success() {
        return Ok(());
    }
    let status: Value = response.json().await?;
    merge_from_manager(&mut stored, &status);

    let db = state.lock_db()?;
    save_run(&db, &stored)?;
    Ok(())
}

/// Merge from manager operation for the product API server.
pub(crate) fn merge_from_manager(stored: &mut StoredRun, status: &Value) {
    let current = status
        .get("current")
        .cloned()
        .filter(|value| !value.is_null());
    let last_result = status
        .get("last_result")
        .cloned()
        .filter(|value| !value.is_null())
        .or_else(|| stored.manager_last_result.clone());
    let source = current.clone().or_else(|| {
        last_result
            .as_ref()
            .and_then(|value| value.get("container").cloned())
    });

    if let Some(agent_report) = status.get("agent_report").filter(|value| !value.is_null()) {
        stored.run.agent_result = agent_report_score(agent_report).or(stored.run.agent_result);
        stored.run.agent_summary = agent_report
            .get("summary")
            .and_then(Value::as_str)
            .map(ToString::to_string)
            .or_else(|| stored.run.agent_summary.clone());
        stored.run.report_answers = agent_report
            .get("answers")
            .cloned()
            .filter(|value| !value.is_null())
            .or_else(|| stored.run.report_answers.clone());
        stored.child_results = agent_report
            .get("child_results")
            .cloned()
            .filter(|value| !value.is_null())
            .or_else(|| stored.child_results.clone());
    }

    stored.manager_current = current;
    stored.manager_last_result = if stored.manager_current.is_some() {
        None
    } else {
        last_result
    };
    stored.manager_langsmith = status
        .get("langsmith")
        .cloned()
        .filter(|value| !value.is_null())
        .or_else(|| stored.manager_langsmith.clone());
    stored.harness_job_id = source
        .as_ref()
        .and_then(harness_job_id)
        .or_else(|| stored.harness_job_id.clone());
    stored.run.report = describe_report(
        stored.manager_current.as_ref(),
        stored.manager_last_result.as_ref(),
    )
    .or_else(|| stored.run.report.clone());
    stored.run.status = infer_run_status(
        source.as_ref(),
        stored.manager_last_result.as_ref(),
        stored.run.agent_result,
    );
    if !matches!(
        stored.run.status,
        RunStatus::Running | RunStatus::Initializing
    ) && stored.run.finished_at.is_none()
    {
        stored.run.finished_at = Some(now_iso());
    }
}

/// Harness job id operation for the product API server.
fn harness_job_id(source: &Value) -> Option<String> {
    source
        .get("container_id")
        .or_else(|| source.get("name"))
        .and_then(Value::as_str)
        .filter(|value| !value.trim().is_empty())
        .map(ToString::to_string)
}

/// Infer run status operation for the product API server.
pub(crate) fn infer_run_status(
    source: Option<&Value>,
    result: Option<&Value>,
    agent_result: Option<f64>,
) -> RunStatus {
    if source
        .and_then(|value| value.get("running"))
        .and_then(Value::as_bool)
        == Some(true)
    {
        return RunStatus::Running;
    }
    if result
        .and_then(|value| value.get("final_reason"))
        .and_then(Value::as_str)
        == Some("stopped")
    {
        return RunStatus::Stopped;
    }
    if result.and_then(runtime_failure).is_some() {
        return RunStatus::Failed;
    }
    if let Some(agent_result) = agent_result {
        if agent_result <= 0.0 {
            return RunStatus::Failed;
        }
        return RunStatus::Done;
    }
    if let Some(exit_code) = source
        .and_then(|value| value.get("exit_code"))
        .and_then(Value::as_i64)
    {
        return if exit_code == 0 {
            RunStatus::Done
        } else {
            RunStatus::Failed
        };
    }
    if source.is_none() {
        RunStatus::Initializing
    } else {
        RunStatus::Done
    }
}

/// Status from current operation for the product API server.
fn status_from_current(current: Option<&Value>) -> Value {
    serde_json::json!({ "ok": true, "current": current, "last_result": null, "agent_report": null, "langsmith": null })
}

/// Agent report score operation for the product API server.
pub(crate) fn agent_report_score(agent_report: &Value) -> Option<f64> {
    agent_report
        .get("score")
        .and_then(Value::as_f64)
        .filter(|score| (0.0..=1.0).contains(score) && score.is_finite())
        .or_else(|| legacy_agent_status_score(agent_report))
}

/// Legacy agent status score operation for the product API server.
fn legacy_agent_status_score(agent_report: &Value) -> Option<f64> {
    match agent_report.get("status").and_then(Value::as_str) {
        Some("pass") => Some(1.0),
        Some("failed") => Some(0.0),
        _ => None,
    }
}
