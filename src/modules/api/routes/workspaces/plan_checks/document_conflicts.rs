use super::{super::export::WorkspaceImport, contracts::{WorkspaceImportPlanSummary, WorkspaceImportPlanBlocker}};

/// Rejects repeated Environment keys across Systems before any resource is persisted.
pub(super) fn check_document_conflicts(
    request: &WorkspaceImport, summary: &mut WorkspaceImportPlanSummary,
    blockers: &mut Vec<WorkspaceImportPlanBlocker>,
) {
    let mut keys = std::collections::HashSet::new();
    for system in &request.systems {
        for key in system.environments.keys() {
            if !keys.insert(key.trim()) {
                summary.conflicts += 1;
                blockers.push(WorkspaceImportPlanBlocker {
                    code: "ambiguous_environment_identity".to_string(),
                    message: format!("Environment key '{key}' appears more than once"),
                    resource_type: "environment".to_string(), resource_key: key.clone(),
                });
            }
        }
    }
}
