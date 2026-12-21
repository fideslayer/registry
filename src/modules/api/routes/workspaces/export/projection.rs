use std::collections::HashSet;

use crate::modules::api::service::{systems_route::System, DeploymentEnvironment, Flow};

use super::{WorkspaceExportEnvironment, WorkspaceExportFlow, WorkspaceExportSystem};

/// Orders projected content, never regenerated IDs or storage iteration order.
///
/// Lowercase names retain human-friendly grouping. Derived ordering breaks ties
/// with exact names and every exported child field in declaration order.
pub(in crate::modules::api::service::workspaces_route) fn export_systems(
    systems: Vec<System>,
    flows: &[Flow],
    environments: &[DeploymentEnvironment],
    keeps_approvals: &HashSet<String>,
) -> Vec<WorkspaceExportSystem> {
    let mut systems = systems
        .into_iter()
        .map(|system| export_system(system, flows, environments, keeps_approvals))
        .collect::<Vec<_>>();
    systems.sort_by(|left, right| {
        left.name
            .to_lowercase()
            .cmp(&right.name.to_lowercase())
            .then_with(|| left.cmp(right))
    });
    systems
}

/// Projects one System and its owned children into portable workspace transfer data.
pub(super) fn export_system(
    system: System,
    flows: &[Flow],
    environments: &[DeploymentEnvironment],
    keeps_approvals: &HashSet<String>,
) -> WorkspaceExportSystem {
    let id = system.id;
    WorkspaceExportSystem {
        pr_gate_approval: system.pr_gate_approval,
        name: system.name,
        dismiss_stale_approvals: !keeps_approvals.contains(&id),
        flows: {
            let mut owned_flows = flows
                .iter()
                .filter(|flow| flow.system_id.as_deref() == Some(id.as_str()))
                .map(|flow| WorkspaceExportFlow {
                    name: flow.name.clone(),
                    instructions: flow.instructions.clone(),
                    mermaid_flowchart: (!flow.mermaid_flowchart.is_empty())
                        .then(|| flow.mermaid_flowchart.clone()),
                    tags: flow.tags.clone(),
                })
                .collect::<Vec<_>>();
            owned_flows.sort_by(|left, right| {
                left.name
                    .to_lowercase()
                    .cmp(&right.name.to_lowercase())
                    .then_with(|| left.cmp(right))
            });
            owned_flows
        },
        environments: environments
            .iter()
            .filter(|environment| environment.reference.scoped_system_id() == Some(id.as_str()))
            .map(|environment| {
                (
                    environment.reference.key().as_str().to_string(),
                    WorkspaceExportEnvironment {
                        prompt: environment.prompt.clone(),
                    },
                )
            })
            .collect(),
    }
}
