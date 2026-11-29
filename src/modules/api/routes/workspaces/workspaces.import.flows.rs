#[cfg(test)]
#[path = "workspaces.import.flows_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "workspaces.import.flows_parity_tests.rs"]
mod parity_tests;

#[cfg(test)]
#[path = "workspaces.import.flows_rejection_parity_tests.rs"]
mod rejection_parity_tests;

#[cfg(test)]
#[path = "workspaces.import.flows_blank_instructions_parity_tests.rs"]
mod blank_instructions_parity_tests;

#[cfg(test)]
#[path = "workspaces.import.flows_export_roundtrip_tests.rs"]
mod export_roundtrip_tests;

use super::super::super::export::WorkspaceExportFlow;
use crate::modules::api::service::{
    flows_route_service::content::{new_flow, FlowIdentity, RequiredFlowContent},
    now_iso, ApiError, Flow,
};

/// Materializes portable Flow content while preserving an unambiguous destination identity.
///
/// Required-name validation is delegated to the shared content layer; the trim here is only
/// for matching an existing Flow by display name, not for accepting or rejecting the import.
pub(super) fn imported_flow(
    flow: &WorkspaceExportFlow,
    system_id: &str,
    existing: &[Flow],
) -> Result<Flow, ApiError> {
    let name = flow.name.trim();
    let matches = existing
        .iter()
        .filter(|current| {
            current.system_id.as_deref() == Some(system_id) && current.name.trim() == name
        })
        .collect::<Vec<_>>();
    let current = match matches.as_slice() {
        [current] => Some(*current),
        _ => None,
    };

    new_flow(
        FlowIdentity {
            id: current.map_or_else(|| uuid::Uuid::new_v4().to_string(), |value| value.id.clone()),
            system_id: system_id.to_string(),
            report_ids: current.map_or_else(Vec::new, |value| value.report_ids.clone()),
            created_at: current.map_or_else(now_iso, |value| value.created_at.clone()),
        },
        RequiredFlowContent {
            name: flow.name.clone(),
            instructions: flow.instructions.clone(),
            mermaid_flowchart: flow.mermaid_flowchart.clone(),
            tags: flow.tags.clone(),
        },
    )
}
