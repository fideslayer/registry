use crate::modules::api::service::{systems_route::System, DeploymentEnvironment, Flow};

use super::{WorkspaceExportEnvironment, WorkspaceExportFlow, WorkspaceExportSystem};

/// Projects one System and its owned children into portable workspace transfer data.
pub(super) fn export_system(
    system: System,
    flows: &[Flow],
    environments: &[DeploymentEnvironment],
) -> WorkspaceExportSystem {
    let id = system.id;
    WorkspaceExportSystem {
        name: system.name,
        flows: flows
            .iter()
            .filter(|flow| flow.system_id.as_deref() == Some(id.as_str()))
            .map(|flow| WorkspaceExportFlow {
                name: flow.name.clone(),
                instructions: flow.instructions.clone(),
                mermaid_flowchart: (!flow.mermaid_flowchart.is_empty())
                    .then(|| flow.mermaid_flowchart.clone()),
            })
            .collect(),
        environments: environments
            .iter()
            .filter(|environment| environment.reference.system_id() == id.as_str())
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
