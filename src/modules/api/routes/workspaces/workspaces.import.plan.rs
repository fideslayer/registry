#[path = "plan_builder/builder.rs"]
/// Builds workspace-import plan projections.
mod builder;
#[path = "workspaces.import.plan.contracts.rs"]
/// Defines workspace-import plan contracts.
mod contracts;
#[path = "plan_checks/document_conflicts.rs"]
/// Rejects ambiguous document identities.
mod document_conflicts;
#[path = "plan_projections/environment.rs"]
/// Projects imported Environments into import-plan actions and blockers.
mod environment_projection;
#[path = "plan_projections/flow.rs"]
/// Projects destination Flow identities and portable content.
mod flow_projection;
#[path = "plan_checks/identity.rs"]
/// Produces import-plan conflict and fingerprint identities.
mod identity;
#[path = "plan_builder/persistence.rs"]
/// Persists workspace-import plan state.
mod persistence;
#[path = "plan_builder/route.rs"]
/// Handles workspace-import plan requests.
mod route;
#[path = "plan_projections/system.rs"]
/// Projects imported Systems into an import plan.
mod system_projection;
#[path = "plan_builder/transition.rs"]
/// Transitions persisted workspace-import plan decisions.
mod transition;

#[cfg(test)]
#[path = "plan_checks/identity_tests.rs"]
/// Covers import-plan fingerprint inputs.
mod identity_tests;

#[path = "plan_checks/budget.rs"]
/// Validates only authoritative writes and binds validation to the applied snapshot.
mod budget;
pub(super) use budget::require_fingerprint;
pub(super) use builder::build_workspace_import_plan;
pub(super) use contracts::{StoredWorkspaceImportPlan, WorkspaceImportPlanWarning};
pub(super) use persistence::load_plan;
pub(crate) use route::{__path_plan_workspace_import, plan_workspace_import};
pub(super) use transition::transition_plan;
