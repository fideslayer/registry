/// Provides persistence mutations for Registry Systems.
#[path = "systems.repository.mutations.rs"]
mod systems_repository_mutations;
/// Provides persisted System lookup queries.
#[path = "systems.repository.lookup.rs"]
mod systems_repository_lookup;
/// Provides persisted System listing queries.
#[path = "systems.repository.list.rs"]
mod systems_repository_list;
/// Provides shared System query projections.
#[path = "systems.repository.projection.rs"]
mod systems_repository_projection;

pub(crate) use systems_repository_list::{load_systems, load_systems_for_workspace};
pub(crate) use systems_repository_lookup::{load_system, load_system_by_workspace_and_name};
pub(crate) use systems_repository_mutations::{
    delete_system_by_id, save_system, update_system_name, update_system_pr_gate_approval,
};
