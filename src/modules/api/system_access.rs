/// Applies system-level action policies.
#[path = "system_access/system_action_policy.rs"]
mod system_action_policy;
/// Calls Auth Service for system authorization decisions.
#[path = "system_access/authorization_client.rs"]
mod authorization_client;
/// Builds Auth Service authorization request payloads.
#[path = "system_access/authorization_payload.rs"]
mod authorization_payload;
/// Sends Auth Service authorization requests.
#[path = "system_access/authorization_request.rs"]
mod authorization_request;
/// Checks trusted gateway workspace scope.
#[path = "system_access/gateway_workspace_scope.rs"]
mod gateway_workspace_scope;
/// Confirms signed gateway identities against Auth Service without forwarding a bearer.
#[path = "system_access/gateway_service_authorization.rs"]
mod gateway_service_authorization;
/// Checks Auth Service workspace membership.
#[path = "system_access/workspace_membership.rs"]
mod workspace_membership;
/// Validates identifiers used by system policies.
#[path = "system_access/system_identifiers.rs"]
mod system_identifiers;
/// Resolves run ownership for system visibility.
#[path = "system_access/run_system_scope.rs"]
mod run_system_scope;

pub(crate) use run_system_scope::{load_runs_with_flows, run_belongs_to_viewable_system};
pub(crate) use system_action_policy::{can_view_system, require_system_action};
pub(crate) use system_identifiers::{normalized_system_id, required_flow_system_id};
pub(crate) use workspace_membership::require_workspace_membership;
