use serde_json::{Map, Value};

use super::{
    adapter_trace_context, adapter_trace_id, adapter_traceparent, now_iso, save_run, startup_task,
    AppState, DeploymentEnvironment, EnvironmentRef, EnvironmentSettings, Flow, Run, RunStatus,
    RunTrigger, StoredRun, Uuid,
};

/// Provides selected deployment-environment lookup for run creation.
#[path = "runs.create.environment.rs"]
mod create_environment;
use create_environment::selected_environment;

use crate::modules::api::service::ApiError;

#[path = "runs.create.manager_start.rs"]
/// Contains runtime-manager startup request and failure handling.
mod manager_start;
pub(crate) use manager_start::start_manager_run;

/// Options used when creating a run through the shared enqueue path.
pub(crate) struct CreateRunOptions {
    /// Canonical System-scoped deployment Environment selected for this Run.
    pub(crate) environment: Option<EnvironmentRef>,
}

/// Creates and persists a Ready flow Run before any manager startup.
pub(crate) async fn create_stored_run_for_flow(
    state: &AppState,
    flow: &Flow,
    options: CreateRunOptions,
) -> Result<StoredRun, ApiError> {
    let mut stored = stored_run(flow, options);
    stored.trace_id = Some(adapter_trace_id(&stored.run.id));
    stored.traceparent = Some(adapter_traceparent(&stored.run.id));
    state.with_db(|db| save_run(db, &stored))?;
    Ok(stored)
}

/// Builds the initial stored run record before manager startup.
fn stored_run(flow: &Flow, options: CreateRunOptions) -> StoredRun {
    StoredRun {
        run: Run {
            id: Uuid::new_v4().to_string(),
            flow_id: flow.id.clone(),
            status: RunStatus::Ready,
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
            deleted_at: None,
            trigger: RunTrigger::Manual,
            environment: options.environment,
            execution_target: None,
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


/// Builds the runtime manager start payload for a run.
pub(crate) fn manager_start_payload(
    flow: &Flow,
    run: &Run,
    settings: &EnvironmentSettings,
    reports: &[super::Report],
    api_base_url: &str,
) -> Result<Value, ApiError> {
    let run_prefix = run.id.chars().take(8).collect::<String>();
    let environment = selected_environment(settings, run);
    let environment_key = run
        .environment
        .as_ref()
        .map(|reference| reference.key().as_str());
    let system_name = environment.and_then(|item| item.system_name.as_deref());
    let artifacts_s3_prefix = format!("runs/{}", run.id);
    let langsmith_metadata = serde_json::json!({
        "fideslayer_run_id": run.id,
        "fideslayer_flow_id": flow.id,
        "fideslayer_system_name": system_name,
        "fideslayer_environment_key": environment_key,
        "fideslayer_trace_id": adapter_trace_id(&run.id),
        "fideslayer_trigger": run.trigger,
    });
    let trace_context = adapter_trace_context(flow, run);
    let trace_context_json = trace_context.to_string();
    let langsmith_metadata_json = langsmith_metadata.to_string();
    let mut env = Map::new();
    env.insert(
        "BRIDGE_FIDESLAYER_TASK_JSON".to_string(),
        Value::String(serde_json::to_string(&startup_task(flow, run, settings, reports))?),
    );
    for (key, value) in [
        ("FIDESLAYER_RUN_ID", Some(run.id.as_str())),
        ("FIDESLAYER_FLOW_ID", Some(flow.id.as_str())),
        ("FIDESLAYER_SYSTEM_NAME", system_name),
        (
            "FIDESLAYER_ENVIRONMENT_SYSTEM_ID",
            run.environment
                .as_ref()
                .map(super::environment_ref::EnvironmentRef::system_id),
        ),
        ("FIDESLAYER_ENVIRONMENT_KEY", environment_key),
        ("FIDESLAYER_API_BASE_URL", Some(api_base_url.trim_end_matches('/'))),
        ("FIDESLAYER_ARTIFACTS_S3_PREFIX", Some(artifacts_s3_prefix.as_str())),
        ("BRIDGE_TRACE_CONTEXT_JSON", Some(trace_context_json.as_str())),
        ("OTEL_TRACE_CONTEXT", Some(trace_context_json.as_str())),
        ("LANGSMITH_METADATA", Some(langsmith_metadata_json.as_str())),
        (
            "LANGSMITH_PI_METADATA",
            Some(langsmith_metadata_json.as_str()),
        ),
    ] {
        if let Some(value) = value.filter(|value| !value.is_empty()) {
            env.insert(key.to_string(), Value::String(value.to_string()));
        }
    }
    Ok(serde_json::json!({
        "name": format!("fideslayer-run-{run_prefix}"),
        "env": env
    }))
}