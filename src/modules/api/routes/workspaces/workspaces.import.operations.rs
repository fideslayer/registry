#[path = "workspaces.import.apply.rs"]
/// Applies a validated workspace import.
mod apply;
#[path = "workspaces.import.preparation.rs"]
/// Prepares import resources without persistence.
mod preparation;
#[path = "workspaces.import.validation.rs"]
/// Validates portable import documents.
mod validation;
#[path = "workspaces.import.systems.rs"]
/// Persists imported System records.
mod systems;
#[path = "workspaces.import.resources.rs"]
/// Persists imported Flow and Environment records.
mod resources;
#[path = "import_environment/environments.rs"]
/// Reconciles imported Environment records.
mod environments;
#[path = "workspaces.import.flows.rs"]
/// Materializes imported Flow records.
mod flows;
#[path = "workspaces.import.system.rs"]
/// Materializes imported System records.
mod system;
#[path = "import_environment/environment.rs"]
/// Materializes imported Environment records.
mod environment;

#[path = "workspaces.import.transaction.rs"]
/// Provides an atomic serializable import boundary.
mod transaction;
pub(crate) use transaction::import_transaction;
#[cfg(test)]
pub(crate) use apply::apply_workspace_import;
pub(crate) use apply::apply_workspace_import_in_transaction;
pub(crate) use preparation::prepare_import;
pub(crate) use validation::validate_import_version;
