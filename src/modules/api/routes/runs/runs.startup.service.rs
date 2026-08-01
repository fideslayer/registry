use chrono::Utc;
use serde_json::Value;

use super::{agent_policy, EnvironmentSettings, Flow, Run};

/// Startup task operation for the product API server.
pub(crate) fn startup_task(flow: &Flow, run: &Run, settings: &EnvironmentSettings) -> Value {
    let policy = agent_policy(flow, run);
    let environment = selected_environment(settings, flow, run);
    let environment_prompt = environment.map(|item| item.initial_prompt.as_str());
    let environment_site_url = environment.and_then(|item| item.site_url.as_deref());
    let system_name = environment.and_then(|item| item.system_name.as_deref());
    serde_json::json!({
        "prompt": task_prompt(environment_prompt, &flow.goal),
        "site_url": environment_site_url.or_else(|| environment_prompt.and_then(extract_first_url)).unwrap_or(flow.site_url.as_str()),
        "environment_key": run.environment_key,
        "system_name": system_name,
        "environment_prompt": environment_prompt,
        "environment_runtime": super::EnvironmentRuntime::Kubernetes,
        "auth_hint": flow.auth_hint,
        "success_hint": flow.success_hint,
        "report_template": flow.report_template,
        "agent_policy": policy,
        "flow_id": flow.id,
        "flow_name": flow.name,
        "run_id": run.id,
        "artifacts_dir": "/artifacts",
        "trace_context": adapter_trace_context(flow, run)
    })
}

/// Select the run environment prompt when the run explicitly chose an environment.
fn selected_environment<'flow>(
    settings: &'flow EnvironmentSettings,
    flow: &'flow Flow,
    run: &Run,
) -> Option<&'flow super::FlowEnvironment> {
    run.environment_key
        .as_deref()
        .and_then(|key| settings.environments.get(key))
        .or_else(|| {
            run.environment_key
                .as_deref()
                .and_then(|key| flow.environments.get(key))
        })
        .or_else(|| flow.environments.values().next())
}

/// Build the task prompt by prepending the selected environment instruction.
fn task_prompt(environment_prompt: Option<&str>, goal: &str) -> String {
    match environment_prompt {
        Some(prompt) if !prompt.trim().is_empty() => format!("{}\n\n{goal}", prompt.trim()),
        _ => goal.to_string(),
    }
}

/// Extract the first HTTP URL from an environment prompt.
fn extract_first_url(prompt: &str) -> Option<&str> {
    prompt
        .split_whitespace()
        .find(|word| word.starts_with("https://") || word.starts_with("http://"))
        .map(|word| word.trim_end_matches(['.', ',', ')', ']']))
}

/// Adapter trace context operation for the product API server.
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
