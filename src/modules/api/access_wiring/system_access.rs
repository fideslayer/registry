//! Signed REST mode is selected only when Authorization is absent; malformed
//! bearer headers never downgrade. Both MCP_API_KEY and the HMAC context secret
//! are required. Signed workspace must match the destination resource.
//!
//! Auth Service remains authoritative: verify the key/assertion here, then send
//! its projected user_id, workspace and action using the internal service key.
//! Current persisted membership, role and active workspace determine access;
//! members read/write, owners delete/manage access. Gateway also gates mutations
//! by external scopes and capabilities, never forwarding a bearer to Registry.
//!
//! The v1 verifier accepts now minus 60 seconds through now. Nonces are signed
//! but not single-use: there is no replay store. Controller/database regression
//! tests live in api_gateway_signed_rest_auth_*; Gateway scripts/signed_rest_e2e.py
//! exercises real services with disposable credentials and PostgreSQL databases.

/// Applies system-level action policies.
#[path = "../system_access/system_action_policy.rs"]
mod system_action_policy;
/// Decides System visibility for list routes.
#[path = "../system_access/viewable_systems.rs"]
mod viewable_systems;
/// Calls Auth Service for system authorization decisions.
#[path = "../system_access/authorization/client.rs"]
mod authorization_client;
/// Builds Auth Service authorization request payloads.
#[path = "../system_access/authorization/payload.rs"]
mod authorization_payload;
/// Sends Auth Service authorization requests.
#[path = "../system_access/authorization/request.rs"]
mod authorization_request;
/// Checks trusted gateway workspace scope.
#[path = "../system_access/gateway/workspace_scope.rs"]
mod gateway_workspace_scope;
/// Confirms signed gateway identities against Auth Service without forwarding a bearer.
#[path = "../system_access/gateway/service_authorization.rs"]
mod gateway_service_authorization;
/// Checks Auth Service workspace membership.
#[path = "../system_access/workspace_membership.rs"]
mod workspace_membership;
/// Validates identifiers used by system policies.
#[path = "../system_access/system_identifiers.rs"]
mod system_identifiers;
/// Resolves run ownership for system visibility.
#[path = "../system_access/run_system_scope.rs"]
mod run_system_scope;

pub(crate) use run_system_scope::{load_runs_with_flows, run_belongs_to_viewable_system};
pub(crate) use system_action_policy::{
    can_view_system, require_list_caller, require_system_action, require_system_action_origin,
};
pub(crate) use viewable_systems::viewable_system_ids;
pub(crate) use system_identifiers::{normalized_system_id, parsed_system_id, required_flow_system_id};
pub(crate) use gateway_service_authorization::verified_gateway_principal;
pub(crate) use workspace_membership::{require_scoped_workspace_action, require_workspace_membership};
