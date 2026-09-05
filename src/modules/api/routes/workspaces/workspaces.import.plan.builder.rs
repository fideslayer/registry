use super::{
    contracts::{
        WorkspaceImportPlan, WorkspaceImportPlanAction, WorkspaceImportPlanFlow,
        WorkspaceImportPlanSummary,
    },
    super::export::WorkspaceImport,
    super::import::{prepare_import, validate_import_version},
    environment_projection::project_environment,
    identity::plan_fingerprint,
    system_projection::project_system,
};
use crate::modules::api::service::{
    load_environment_settings, ApiError, AppState,
};

/// Builds the authoritative diff and a stable fingerprint without persistence.
pub(crate) fn build_workspace_import_plan(
    state: &AppState,
    workspace_id: &str,
    request: &WorkspaceImport,
) -> Result<(WorkspaceImportPlan, String), ApiError> {
    validate_import_version(&request.version)?;
    let prepared = prepare_import(state, workspace_id, &request.systems)?;
    let existing_environments = state.with_db(load_environment_settings)?.environments;
    let mut summary = WorkspaceImportPlanSummary::default();
    let mut systems = Vec::with_capacity(prepared.len());
    let mut flows = Vec::new();
    let mut environments = Vec::new();
    let mut blockers = Vec::new();

    for (system, system_data) in prepared {
        systems.push(project_system(state, workspace_id, &system, &mut summary)?);
        summary.flows_create += system_data.flows.len();
        flows.extend(system_data.flows.into_iter().map(|flow| WorkspaceImportPlanFlow {
            system: system.name.clone(),
            name: flow.name,
            instructions: flow.instructions,
            action: WorkspaceImportPlanAction::Create,
        }));

        environments.extend(system_data.environments.into_iter().map(|proposed| {
            project_environment(proposed, &system.name, &existing_environments, &mut summary, &mut blockers)
        }));
    }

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
    };
    let fingerprint = plan_fingerprint(&plan)?;
    plan.plan_id = String::new();
    Ok((plan, fingerprint))
}
