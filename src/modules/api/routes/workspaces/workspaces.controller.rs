#[path = "delete/delete.route.rs"]
/// Provides the delete-all-data route of a Workspace.
mod delete;
#[path = "delete/delete.store.rs"]
/// Provides the rows that Workspace deletion removes.
mod delete_store;
#[cfg(test)]
#[path = "delete/delete.tests.rs"]
mod delete_tests;
#[path = "workspaces.export.rs"]
/// Provides internal `export` behavior.
mod export;
#[path = "workspaces.import.rs"]
/// Provides internal `import` behavior.
mod import;
#[path = "import_decision/decision.rs"]
/// Provides internal `import_decision` behavior.
mod import_decision;
#[path = "workspaces.import.plan.rs"]
/// Provides internal `import_plan` behavior.
mod import_plan;
#[cfg(test)]
#[path = "import_support/test_support.rs"]
mod import_test_support;
#[cfg(test)]
pub(crate) use import_test_support::{import_plan_for_test, legacy_import_plan_for_test, import_fingerprint_for_test};
#[cfg(test)]
pub(crate) use import::apply_workspace_import as apply_import_for_test;
#[path = "workspace_crud/memberships.rs"]
/// Provides Workspace membership route behavior.
mod memberships;
#[path = "orphans/orphans.auth_service.rs"]
/// Asks Auth Service which Workspace ids still exist.
mod orphans_auth_service;
#[path = "orphans/orphans.route.rs"]
/// Provides the operator route that removes the data of Workspaces Auth Service lost.
mod orphans;
#[path = "orphans/orphans.store.rs"]
/// Provides the Workspace ids that Registry tables hold.
mod orphans_store;
#[path = "workspace_crud/reads.rs"]
/// Provides Workspace read route behavior.
mod reads;

pub(crate) use orphans::{
    clean_orphaned_workspaces, refuse_orphans_method, BODY_LIMIT_BYTES as ORPHANS_BODY_LIMIT_BYTES,
};
pub(crate) use delete::{__path_delete_workspace_data, delete_workspace_data};
pub(crate) use export::{__path_export_workspace, export_workspace};
#[cfg(test)]
pub(crate) use export::{
    WorkspaceExportEnvironment, WorkspaceExportFlow, WorkspaceExportSystem, WorkspaceImport,
};
pub(crate) use import::{__path_import_workspace, import_workspace};
pub(crate) use import_decision::{__path_decide_workspace_import, decide_workspace_import};
pub(crate) use import_plan::{__path_plan_workspace_import, plan_workspace_import};
pub(crate) use memberships::{
    __path_create_workspace_membership, __path_delete_workspace_membership,
    __path_list_workspace_memberships, __path_update_workspace_membership,
    create_workspace_membership, delete_workspace_membership, list_workspace_memberships,
    update_workspace_membership,
};
pub(crate) use reads::{__path_get_workspace, __path_list_workspaces, get_workspace, list_workspaces};
