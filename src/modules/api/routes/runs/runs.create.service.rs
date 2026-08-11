use axum::http::HeaderMap;
use serde_json::Value;

use super::{
    adapter_trace_context, adapter_trace_id, adapter_traceparent, load_environment_settings,
    now_iso, save_run, startup_task, AppState, Flow, Run, RunStatus, RunTrigger, StoredRun, Uuid,
};

use crate::modules::api::service::runs_status::{merge_from_manager, status_from_current};
use crate::modules::api::service::ApiError;

use super::{EnvironmentSettings, FlowEnvironment};

/// Options used when creating a run through the shared enqueue path.
pub(crate) struct CreateRunOptions {
    /// Trigger source for the run.
    pub(crate) trigger: RunTrigger,
    /// Owning schedule id for scheduled runs.
    pub(crate) schedule_id: Option<String>,
    /// Scheduled occurrence time for scheduled runs.
    pub(crate) scheduled_for: Option<String>,
    /// Environment identity selected for this run.
    pub(crate) environment_key: Option<String>,
}

/// Enqueues a flow run through the manager and stores normalized run state.
pub(crate) async fn create_run_for_flow(
    state: &AppState,
    flow: &Flow,
    options: CreateRunOptions,
) -> Result<StoredRun, ApiError> {
    let mut stored = stored_run(flow, options);
    stored.trace_id = Some(adapter_trace_id(&stored.run.id));
    stored.traceparent = Some(adapter_traceparent(&stored.run.id));
    {
        let mut db = state.lock_db()?;
        save_run(&mut db, &stored)?;
    }
    start_manager_run(state, flow, &mut stored).await?;
    let mut db = state.lock_db()?;
    save_run(&mut db, &stored)?;
    Ok(stored)
}

/// Builds the initial stored run record before manager startup.
fn stored_run(flow: &Flow, options: CreateRunOptions) -> StoredRun {
    StoredRun {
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
            trigger: options.trigger,
            schedule_id: options.schedule_id,
            scheduled_for: options.scheduled_for,
            environment_key: options.environment_key,
        },
        manager_current: None,
        manager_last_result: None,
        manager_langsmith: None,
        trace_id: None,
        traceparent: None,
        harness_job_id: None,
        child_results: None,
    }
}

/// Calls the runtime manager start endpoint and merges its response.
async fn start_manager_run(
    state: &AppState,
    flow: &Flow,
    stored: &mut StoredRun,
) -> Result<(), ApiError> {
    let environment_settings = {
        let mut db = state.lock_db()?;
        load_environment_settings(&mut db)?
    };
    let manager_start = manager_start_payload(
        flow,
        &stored.run,
        &environment_settings,
        &state.settings.api_base_url,
    )?;
    let mut trace_headers = HeaderMap::new();
    crate::telemetry::inject_current_context(&mut trace_headers);
    match state
        .client
        .post(format!("{}/start", state.settings.manager_base_url))
        .headers(trace_headers)
        .json(&manager_start)
        .send()
        .await
    {
        Ok(response) if response.status().is_success() => {
            let body: Value = response.json().await?;
            stored.manager_current = body.get("current").cloned();
            let status = status_from_current(stored.manager_current.as_ref());
            merge_from_manager(stored, &status);
        }
        Ok(response) => manager_start_failed(stored, &format!("HTTP {}", response.status())),
        Err(error) => manager_start_failed(stored, &error.to_string()),
    }
    Ok(())
}

/// Builds the runtime manager start payload for a run.
pub(crate) fn manager_start_payload(
    flow: &Flow,
    run: &Run,
    settings: &EnvironmentSettings,
    api_base_url: &str,
) -> Result<Value, ApiError> {
    let run_prefix = run.id.chars().take(8).collect::<String>();
    let environment = selected_environment(settings, flow, run);
    let environment_key = run
        .environment_key
        .as_deref()
        .or_else(|| environment.map(|(key, _)| key.as_str()));
    let system_name = environment.and_then(|(_, item)| item.system_name.as_deref());
    let runtime = environment.map_or(super::EnvironmentRuntime::Kubernetes, |(_, item)| {
        item.runtime
    });
    let target_base_url = environment
        .and_then(|(_, item)| item.site_url.as_deref())
        .unwrap_or(flow.site_url.as_str());
    let artifacts_s3_prefix = format!("runs/{}", run.id);
    let langsmith_metadata = serde_json::json!({
        "fideslayer_run_id": run.id,
        "fideslayer_flow_id": flow.id,
        "fideslayer_system_name": system_name,
        "fideslayer_environment_key": environment_key,
        "fideslayer_trace_id": adapter_trace_id(&run.id),
        "fideslayer_trigger": run.trigger,
        "fideslayer_schedule_id": run.schedule_id,
    });
    let trace_context = adapter_trace_context(flow, run);
    Ok(serde_json::json!({
        "name": format!("fideslayer-run-{run_prefix}"),
        "runtime": runtime,
        "env": {
            "BRIDGE_FIDESLAYER_TASK_JSON": serde_json::to_string(&startup_task(flow, run, settings))?,
            "FIDESLAYER_RUN_ID": run.id,
            "FIDESLAYER_FLOW_ID": flow.id,
            "FIDESLAYER_SYSTEM_NAME": system_name,
            "FIDESLAYER_ENVIRONMENT_KEY": environment_key,
            "FIDESLAYER_TARGET_BASE_URL": target_base_url,
            "FIDESLAYER_API_BASE_URL": api_base_url.trim_end_matches('/'),
            "FIDESLAYER_ARTIFACTS_S3_PREFIX": artifacts_s3_prefix,
            "BRIDGE_TRACE_CONTEXT_JSON": trace_context.to_string(),
            "OTEL_TRACE_CONTEXT": trace_context.to_string(),
            "LANGSMITH_METADATA": langsmith_metadata.to_string(),
            "LANGSMITH_PI_METADATA": langsmith_metadata.to_string()
        }
    }))
}

/// Marks a run failed because manager startup did not produce a trustworthy run.
fn manager_start_failed(stored: &mut StoredRun, reason: &str) {
    stored.run.status = RunStatus::Failed;
    stored.run.report = Some(format!("manager start failed: {reason}"));
    stored.run.finished_at = Some(now_iso());
}

/// Select the concrete environment for this run, falling back to the first configured one.
fn selected_environment<'flow>(
    settings: &'flow EnvironmentSettings,
    flow: &'flow Flow,
    run: &Run,
) -> Option<(&'flow String, &'flow FlowEnvironment)> {
    let selected = run
        .environment_key
        .as_deref()
        .and_then(|key| settings.environments.get_key_value(key))
        .or_else(|| {
            run.environment_key
                .as_deref()
                .and_then(|key| flow.environments.get_key_value(key))
        });
    selected
        .or_else(|| settings.environments.iter().next())
        .or_else(|| flow.environments.iter().next())
}
