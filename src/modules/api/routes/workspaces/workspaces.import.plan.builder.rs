use super::{
    super::export::WorkspaceImport,
    super::import::{prepare_import, validate_import_version},
    contracts::{WorkspaceImportPlan, WorkspaceImportPlanBlocker, WorkspaceImportPlanSummary},
    environment_projection::project_environment,
    flow_projection::project_flow,
    identity::plan_fingerprint,
    system_projection::project_system,
};
use crate::modules::api::service::{load_environment_settings, ApiError, AppState};

/// Builds the authoritative diff and a stable fingerprint without persistence.
pub(crate) fn build_workspace_import_plan(
    state: &AppState,
    workspace_id: &str,
    request: &WorkspaceImport,
) -> Result<(WorkspaceImportPlan, String), ApiError> {
    validate_import_version(&request.version)?;
    let prepared = prepare_import(state, workspace_id, &request.systems)?;
    let persisted_systems = crate::modules::api::service::systems_repository::load_systems(state)?;
    let existing_environments = state
        .with_db(load_environment_settings)?
        .environments
        .into_iter()
        .filter(|environment| {
            persisted_systems
                .iter()
                .any(|system| system.id == environment.reference.system_id())
        })
        .collect::<Vec<_>>();
    let existing_flows = state.with_db(crate::modules::api::service::load_flows)?;
    let mut summary = WorkspaceImportPlanSummary::default();
    let mut systems = Vec::with_capacity(prepared.len());
    let mut flows = Vec::new();
    let mut environments = Vec::new();
    let mut blockers = Vec::new();

    for (system, system_data) in prepared {
        systems.push(project_system(state, workspace_id, &system, &mut summary)?);
        if request
            .systems
            .iter()
            .filter(|entry| entry.name.trim() == system.name)
            .count()
            > 1
        {
            summary.conflicts += 1;
            blockers.push(WorkspaceImportPlanBlocker {
                code: "ambiguous_system_identity".to_string(),
                message: format!("System '{}' appears more than once", system.name),
                resource_type: "system".to_string(),
                resource_key: system.name.clone(),
            });
        }
        for flow in &system_data.flows {
            let duplicate = system_data
                .flows
                .iter()
                .filter(|entry| entry.name == flow.name)
                .count()
                > 1;
            flows.push(project_flow(
                flow.clone(),
                &system.name,
                &existing_flows,
                duplicate,
                &mut summary,
                &mut blockers,
            )?);
        }

        environments.extend(system_data.environments.into_iter().map(|proposed| {
            project_environment(
                proposed,
                &system.name,
                &existing_environments,
                &mut summary,
                &mut blockers,
            )
        }));
    }

    super::document_conflicts::check_document_conflicts(request, &mut summary, &mut blockers);
    let mut plan = WorkspaceImportPlan {
        plan_id: String::new(),
        workspace_id: workspace_id.to_string(),
        status: "pending".to_string(),
        valid: blockers.is_empty(),
        summary,
        systems,
        flows,
        environments,
        blockers,
        warnings: Vec::new(),
    };
    let fingerprint = plan_fingerprint(&plan)?;
    plan.plan_id = String::new();
    Ok((plan, fingerprint))
}
