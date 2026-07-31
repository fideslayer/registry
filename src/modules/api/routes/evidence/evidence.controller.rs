use crate::modules::api::service::runs_status::refresh_running_run;

use super::{
    adapter_status_snapshot, artifact_manifest, artifact_status, artifact_summary,
    extract_artifacts, extract_logs, load_flow, load_run, load_runs, parallelism_review,
    parent_review_result, run_comparison, run_progress, run_timeline, runtime_failure,
    trace_review_status, ApiError, AppState, Arc, AxumPath, Evidence, EvidenceManager, Json, State,
    Value,
};

/// Get evidence operation for the product API server.
pub(crate) async fn get_evidence(
    State(state): State<Arc<AppState>>,
    AxumPath(run_id): AxumPath<String>,
) -> Result<Json<Evidence>, ApiError> {
    if let Err(err) = refresh_running_run(&state).await {
        eprintln!("failed to refresh running run: {err}");
    }
    let (stored, all_runs) = {
        let db = state.lock_db()?;
        let stored = load_run(&db, &run_id)?.ok_or(ApiError::NotFound)?;
        let all_runs = load_runs(&db)?;
        drop(db);
        (stored, all_runs)
    };

    let logs = stored
        .manager_current
        .as_ref()
        .and_then(extract_logs)
        .or_else(|| {
            stored
                .manager_last_result
                .as_ref()
                .and_then(|value| extract_logs(value.get("container")?))
        })
        .unwrap_or_default();
    let artifacts = extract_artifacts(
        stored.manager_current.as_ref(),
        stored.manager_last_result.as_ref(),
    );
    let failure = stored
        .manager_last_result
        .as_ref()
        .and_then(runtime_failure);
    let artifact_summary = artifact_summary(&artifacts, failure);
    let artifact_manifest = artifact_manifest(&stored, &artifacts, failure);
    let artifact_status = artifact_status(&artifact_manifest, &artifact_summary);

    let langsmith =
        enrich_langsmith_trace_url(&state, stored.manager_langsmith.clone(), &stored.run.id).await;
    let trace = trace_review_status(&stored, &artifacts, langsmith.as_ref());
    let run_timeline = run_timeline(&stored.run, &logs, &artifacts, &trace);
    let run_progress = run_progress(&stored, &artifact_summary, &run_timeline);
    let comparison = run_comparison(&stored, &all_runs);
    let flow = {
        let db = state.lock_db()?;
        load_flow(&db, &stored.run.flow_id)?.ok_or(ApiError::NotFound)?
    };
    let parallelism = parallelism_review(&flow, &stored);
    let parent_review = parent_review_result(&stored, &comparison, &parallelism);
    let adapter_status = adapter_status_snapshot(&stored);
    let run = stored.run;

    Ok(Json(Evidence {
        run,
        logs,
        artifacts,
        artifact_summary,
        artifact_manifest,
        artifact_status,
        run_timeline,
        run_progress,
        trace,
        comparison,
        parallelism,
        parent_review,
        adapter_status,
        langsmith,
        manager: EvidenceManager {
            current: stored.manager_current,
            last_result: stored.manager_last_result,
        },
    }))
}

/// Enrich langsmith trace url operation for the product API server.
async fn enrich_langsmith_trace_url(
    state: &AppState,
    langsmith: Option<Value>,
    run_id: &str,
) -> Option<Value> {
    let mut langsmith = langsmith?;
    let has_trace_url = langsmith
        .get("url")
        .and_then(Value::as_str)
        .is_some_and(is_langsmith_trace_url);
    if has_trace_url {
        return Some(langsmith);
    }

    let project = langsmith.get("project")?.as_str()?;
    let Some(app_path) = fetch_langsmith_trace_app_path(state, project, run_id)
        .await
        .ok()
        .flatten()
    else {
        return Some(langsmith);
    };
    let base_url = langsmith
        .get("url")
        .and_then(Value::as_str)
        .filter(|url| !url.trim().is_empty())
        .unwrap_or("https://smith.langchain.com/");
    langsmith["url"] = Value::String(langsmith_app_url(base_url, &app_path));
    Some(langsmith)
}

/// Fetch langsmith trace app path operation for the product API server.
async fn fetch_langsmith_trace_app_path(
    state: &AppState,
    project: &str,
    run_id: &str,
) -> Result<Option<String>, reqwest::Error> {
    let Some(api_key) = &state.settings.langsmith_api_key else {
        return Ok(None);
    };
    let session_url = format!("{}/sessions", state.settings.langsmith_api_url);
    let sessions: Value = state
        .client
        .get(session_url)
        .query(&[("name", project)])
        .header("x-api-key", api_key)
        .send()
        .await?
        .error_for_status()?
        .json()
        .await?;
    let Some(session_id) = sessions
        .as_array()
        .and_then(|items| items.first())
        .and_then(|item| item.get("id"))
        .and_then(Value::as_str)
    else {
        return Ok(None);
    };

    let runs_url = format!("{}/runs/query", state.settings.langsmith_api_url);
    let body = serde_json::json!({
        "session": [session_id],
        "is_root": true,
        "select": ["app_path", "id", "trace_id", "start_time", "extra"],
        "limit": 20,
        "order": "desc"
    });
    let runs: Value = state
        .client
        .post(runs_url)
        .header("x-api-key", api_key)
        .json(&body)
        .send()
        .await?
        .error_for_status()?
        .json()
        .await?;
    Ok(runs
        .as_array()
        .or_else(|| runs.get("runs").and_then(Value::as_array))
        .and_then(|items| {
            items.iter().find(|item| {
                item.get("extra")
                    .and_then(|extra| extra.get("metadata"))
                    .and_then(|metadata| metadata.get("startup_run_id"))
                    .and_then(Value::as_str)
                    == Some(run_id)
            })
        })
        .and_then(|item| item.get("app_path"))
        .and_then(Value::as_str)
        .map(ToString::to_string))
}

/// Langsmith app url operation for the product API server.
fn langsmith_app_url(base_url: &str, app_path: &str) -> String {
    if app_path.starts_with("http://") || app_path.starts_with("https://") {
        return app_path.to_string();
    }
    format!(
        "{}/{}",
        base_url.trim_end_matches('/'),
        app_path.trim_start_matches('/')
    )
}

/// Is langsmith trace url operation for the product API server.
pub(crate) fn is_langsmith_trace_url(url: &str) -> bool {
    url.contains("/r/") || url.contains("/traces/")
}
