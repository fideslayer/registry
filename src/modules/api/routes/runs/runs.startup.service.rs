use chrono::Utc;
use serde_json::Value;

use super::{agent_policy, DeploymentEnvironment, EnvironmentSettings, Flow, Report, Run};

/// Startup task operation for the product API server.
#[cfg_attr(
    not(test),
    expect(
        dead_code,
        reason = "managed remote execution remains unavailable while the runtime is WIP"
    )
)]
pub(crate) fn startup_task(
    flow: &Flow,
    run: &Run,
    settings: &EnvironmentSettings,
    reports: &[Report],
) -> Value {
    let environment = selected_environment(settings, run);
    let environment_prompt = environment.map(|item| item.prompt.as_str());
    let system_name = environment.and_then(|item| item.system_name.as_deref());
    serde_json::json!({
        "prompt": task_prompt(environment_prompt, &flow.skill),
        "environment": run.environment,
        "environment_system_id": run.environment.as_ref().map(super::environment_ref::EnvironmentRef::system_id),
        "environment_key": run.environment.as_ref().map(|reference| reference.key().as_str()),
        "system_name": system_name,
        "environment_prompt": environment_prompt,
        "agent_policy": agent_policy(flow, run),
        "report_templates": reports
            .iter()
            .filter(|report| flow.report_ids.contains(&report.id))
            .map(|report| serde_json::json!({
                "id": report.id,
                "name": report.name,
                "template": report.template
            }))
            .collect::<Vec<_>>(),

        "flow_id": flow.id,
        "flow_name": flow.name,
        "run_id": run.id,
        "artifacts_dir": "/artifacts",
        "trace_context": adapter_trace_context(flow, run)
    })
}

/// Selects the run's System-scoped Environment prompt.
#[cfg_attr(
    not(test),
    expect(
        dead_code,
        reason = "managed remote execution remains unavailable while the runtime is WIP"
    )
)]
fn selected_environment<'settings>(
    settings: &'settings EnvironmentSettings,
    run: &Run,
) -> Option<&'settings DeploymentEnvironment> {
    run.environment.as_ref().and_then(|reference| {
        settings
            .environments
            .iter()
            .find(|environment| environment.reference == *reference)
    })
}

/// Build the task prompt by prepending the selected environment instruction.
#[cfg_attr(
    not(test),
    expect(
        dead_code,
        reason = "managed remote execution remains unavailable while the runtime is WIP"
    )
)]
fn task_prompt(environment_prompt: Option<&str>, skill: &str) -> String {
    match environment_prompt {
        Some(prompt) if !prompt.trim().is_empty() => format!("{}\n\n{skill}", prompt.trim()),
        _ => skill.to_string(),
    }
}

/// Adapter trace context operation for the product API server.
#[cfg_attr(
    not(test),
    expect(
        dead_code,
        reason = "managed remote execution remains unavailable while the runtime is WIP"
    )
)]
pub(crate) fn adapter_trace_context(flow: &Flow, run: &Run) -> Value {
    serde_json::json!({
        "run_id": run.id,
        "flow_id": flow.id,
        "trace_id": adapter_trace_id(&run.id),
        "traceparent": adapter_traceparent(&run.id),
        "span_audience": "timeline",
        "local_trace_artifact": "/artifacts/full-trace.jsonl"
    })
}

/// Adapter trace id operation for the product API server.
pub(crate) fn adapter_trace_id(run_id: &str) -> String {
    let compact = run_id
        .chars()
        .filter(|character| {
            character.is_ascii_digit() || matches!(character, 'a'..='f' | 'A'..='F')
        })
        .map(|character| character.to_ascii_lowercase())
        .collect::<String>();
    format!("{compact:0<32}").chars().take(32).collect()
}

/// Adapter traceparent operation for the product API server.
pub(crate) fn adapter_traceparent(run_id: &str) -> String {
    format!("00-{}-0000000000000001-01", adapter_trace_id(run_id))
}

/// Now iso operation for the product API server.
pub(crate) fn now_iso() -> String {
    Utc::now().to_rfc3339()
}

/// Empty to none operation for the product API server.
pub(crate) fn empty_to_none(value: Option<String>) -> Option<String> {
    value.and_then(|item| {
        let trimmed = item.trim().to_string();
        if trimmed.is_empty() {
            None
        } else {
            Some(trimmed)
        }
    })
}

/// Truncate operation for the product API server.
pub(crate) fn truncate(value: &str, max_chars: usize) -> String {
    value.chars().take(max_chars).collect()
}
