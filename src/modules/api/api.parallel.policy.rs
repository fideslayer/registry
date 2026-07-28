use super::{AgentPolicy, AgentRoleAssignment, Flow, ParallelismStatus, Run};

/// Agent policy operation for the product API server.
pub(crate) fn agent_policy(flow: &Flow, run: &Run) -> AgentPolicy {
    let requested_agent_count = flow.agent_count.unwrap_or(2).max(1);
    let effective_agent_count = requested_agent_count.min(3);
    let parallelism_status = if effective_agent_count == 1 {
        ParallelismStatus::SingleAgent
    } else if requested_agent_count > effective_agent_count {
        ParallelismStatus::Degraded
    } else {
        ParallelismStatus::Complete
    };
    let degraded_reason = (requested_agent_count > effective_agent_count)
        .then(|| "agent_count_capped_at_three".to_string());

    AgentPolicy {
        requested_agent_count,
        effective_agent_count,
        roles: agent_roles(flow, run, effective_agent_count),
        parallelism_status,
        degraded_reason,
    }
}

/// Agent roles operation for the product API server.
fn agent_roles(flow: &Flow, run: &Run, count: u8) -> Vec<AgentRoleAssignment> {
    let defaults = ["primary_path", "challenge_edge", "artifact_audit"];
    let role_count = usize::from(count);
    (0..role_count)
        .map(|index| {
            let role = flow
                .agent_roles
                .as_ref()
                .and_then(|roles| roles.get(index))
                .filter(|role| !role.trim().is_empty())
                .map_or_else(|| defaults[index].to_string(), Clone::clone);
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
