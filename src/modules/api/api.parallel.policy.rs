use super::{AgentPolicy, AgentRoleAssignment, Flow, ParallelismStatus, Run};

/// Agent policy operation for the product API server.
pub(crate) fn agent_policy(flow: &Flow, run: &Run) -> AgentPolicy {
    let requested_agent_count = 2;
    let effective_agent_count = 2;

    AgentPolicy {
        requested_agent_count,
        effective_agent_count,
        roles: agent_roles(flow, run, effective_agent_count),
        parallelism_status: ParallelismStatus::Complete,
        degraded_reason: None,
    }
}

/// Agent roles operation for the product API server.
fn agent_roles(_flow: &Flow, run: &Run, count: u8) -> Vec<AgentRoleAssignment> {
    let defaults = ["primary_path", "challenge_edge", "artifact_audit"];
    let role_count = usize::from(count);
    (0..role_count)
        .map(|index| {
            let role = defaults[index].to_string();
            AgentRoleAssignment {
                agent_run_id: format!("{}-{role}", run.id),
                mission: role_mission(&role).to_string(),
                role,
            }
        })
        .collect()
}

/// Role mission operation for the product API server.
fn role_mission(role: &str) -> &'static str {
    match role {
        "primary_path" => "Execute the core happy path and capture release evidence.",
        "challenge_edge" => "Probe obvious regressions, edge states, and contradictory evidence.",
        "artifact_audit" => {
            "Audit evidence completeness, links, console/network errors, and trace quality."
        }
        _ => "Execute the configured QA role and report concise evidence.",
    }
}
