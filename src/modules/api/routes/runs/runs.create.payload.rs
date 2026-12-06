use serde_json::{Map, Value};

use super::{
    adapter_trace_context, adapter_trace_id, startup_task, EnvironmentSettings, Flow, Report, Run,
};
use crate::modules::api::service::ApiError;

/// Builds the runtime manager start payload for a run.
pub(crate) fn manager_start_payload(
    flow: &Flow,
    run: &Run,
    settings: &EnvironmentSettings,
    reports: &[Report],
    api_base_url: &str,
) -> Result<Value, ApiError> {
    let run_prefix = run.id.chars().take(8).collect::<String>();
    let environment = super::create_environment::selected_environment(settings, run);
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
    let trace_context_json = adapter_trace_context(flow, run).to_string();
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
                .and_then(super::super::environment_ref::EnvironmentRef::scoped_system_id),
        ),
        ("FIDESLAYER_ENVIRONMENT_KEY", environment_key),
        ("FIDESLAYER_API_BASE_URL", Some(api_base_url.trim_end_matches('/'))),
        ("FIDESLAYER_ARTIFACTS_S3_PREFIX", Some(artifacts_s3_prefix.as_str())),
        ("BRIDGE_TRACE_CONTEXT_JSON", Some(trace_context_json.as_str())),
        ("OTEL_TRACE_CONTEXT", Some(trace_context_json.as_str())),
        ("LANGSMITH_METADATA", Some(langsmith_metadata_json.as_str())),
        ("LANGSMITH_PI_METADATA", Some(langsmith_metadata_json.as_str())),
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
