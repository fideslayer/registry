#[path = "import_apply/apply.rs"]
/// Applies a validated workspace import.
mod apply;
#[path = "import_apply/preparation.rs"]
/// Prepares import resources without persistence.
mod preparation;
#[path = "import_apply/shared_environments.rs"]
/// Upserts imported shared Environments per Workspace.
mod shared_environments;
#[path = "import_apply/validation.rs"]
/// Validates portable import documents.
mod validation;
#[path = "import_system/systems.rs"]
/// Persists imported System records.
mod systems;
#[path = "import_support/resources.rs"]
/// Persists imported Flow and Environment records.
mod resources;
#[path = "import_environment/environments.rs"]
/// Reconciles imported Environment records.
mod environments;
#[path = "import_flows/flows.rs"]
/// Materializes imported Flow records.
mod flows;
#[path = "import_system/system.rs"]
/// Materializes imported System records.
mod system;
#[path = "import_environment/environment.rs"]
/// Materializes imported Environment records.
mod environment;

#[path = "import_apply/transaction.rs"]
/// Provides an atomic serializable import boundary.
mod transaction;
pub(crate) use transaction::import_transaction;
#[cfg(test)]
pub(crate) use apply::apply_workspace_import;
pub(crate) use apply::apply_workspace_import_in_transaction;
pub(crate) use preparation::prepare_import;
pub(crate) use validation::validate_import_version;
