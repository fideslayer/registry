use sha2::{Digest, Sha256};
use super::contracts::{WorkspaceImportPlanAction as Action, WorkspaceImportPlanBlocker,
    WorkspaceImportPlanFlow, WorkspaceImportPlanSummary};
use crate::modules::api::service::{ApiError, Flow};

/// Projects a Flow using destination identity, never an arbitrary first match.
pub(super) fn project_flow(
    proposed: Flow, system: &str, existing: &[Flow], duplicate: bool,
    summary: &mut WorkspaceImportPlanSummary, blockers: &mut Vec<WorkspaceImportPlanBlocker>,
) -> Result<WorkspaceImportPlanFlow, ApiError> {
    let matches = existing.iter().filter(|flow| {
        flow.system_id == proposed.system_id && flow.name.trim() == proposed.name
    }).collect::<Vec<_>>();
    let current = match matches.as_slice() { [flow] => Some(*flow), _ => None };
    let action = if duplicate || matches.len() > 1 {
        summary.conflicts += 1;
        blockers.push(WorkspaceImportPlanBlocker {
            code: "ambiguous_flow_identity".to_string(),
            message: format!("Flow '{}' in System '{system}' has an ambiguous name", proposed.name),
            resource_type: "flow".to_string(), resource_key: proposed.name.clone(),
        });
        Action::Conflict
    } else if let Some(flow) = current {
        if flow.instructions == proposed.instructions && flow.mermaid_flowchart == proposed.mermaid_flowchart {
            summary.flows_unchanged += 1;
            Action::Unchanged
        } else {
            summary.flows_update += 1;
            Action::Update
        }
    } else {
        summary.flows_create += 1;
        Action::Create
    };
    let current_revision = current.map(|flow| serde_json::to_vec(flow)
        .map(|bytes| hex::encode(Sha256::digest(bytes)))).transpose()?;
    Ok(WorkspaceImportPlanFlow {
        system: system.to_string(), name: proposed.name, instructions: proposed.instructions,
        mermaid_flowchart: proposed.mermaid_flowchart, id: current.map(|flow| flow.id.clone()),
        current_revision, action,
    })
}
