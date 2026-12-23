#[path = "../routes/workspaces/workspaces.proxy.rs"]
/// Provides internal `workspaces_proxy` behavior.
pub(crate) mod workspaces_proxy;
#[path = "../routes/workspaces/workspaces.controller.rs"]
/// Provides internal `workspaces_route` behavior.
mod workspaces_route;
#[path = "../routes/workspaces/workspace_crud/writes.rs"]
/// Provides internal `workspaces_writes` behavior.
mod workspaces_writes;
