/// System read endpoint operations.
#[path = "systems.controller.reads.rs"]
mod reads;
/// System mutation endpoint operations.
#[path = "systems.controller.mutations.rs"]
mod mutations;

pub(crate) use super::systems_contracts::{
    ApprovalScope, CreateSystemRequest, PrGateApproval, System, UpdateSystemRequest,
};
#[cfg(test)]
pub(crate) use super::systems_contracts::ListSystemsQuery;
pub(crate) use mutations::{
    __path_create_system, __path_delete_system, __path_update_system, create_system, delete_system,
    update_system,
};
pub(crate) use reads::{__path_get_system, __path_list_systems, get_system, list_systems};
