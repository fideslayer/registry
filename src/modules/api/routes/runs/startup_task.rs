use serde_json::Value;

use super::{
    adapter_trace_context, agent_policy, DeploymentEnvironment, EnvironmentSettings, Flow, Report,
    Run,
};

/// Builds the complete runtime startup task from the selected Flow, Run, and Environment.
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

/// Selects the Run's System-scoped Environment prompt.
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

/// Prepends the selected Environment instruction to the Flow skill.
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
