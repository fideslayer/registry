#[path = "api.service.rs"]
/// Module containing service behavior for the product API server.
pub mod service;

#[path = "persistence_boundary/migrations.rs"]
/// Module containing checked-in database migration behavior.
pub mod migrations;

#[path = "persistence_boundary/query.rs"]
/// Module containing the application query-builder boundary.
pub mod query;

#[path = "clock/clock.rs"]
/// Provides the current time as Unix seconds and RFC 3339 text.
pub(crate) mod clock;

#[path = "access_wiring/action_origin.rs"]
/// Records and reads how each Run, Run review and Report write arrived.
pub(crate) mod action_origin;

/// Provides the Run response with its write origin.
#[path = "routes/runs/run_crud/runs.crud.response.rs"]
pub(crate) mod run_response;

/// The fixed label shown for an MCP client in place of its own name.
#[path = "action_origin/client_label.rs"]
pub(crate) mod action_origin_client_label;

/// Maps verified gateway principals to write origins.
#[path = "action_origin/principal.rs"]
pub(crate) mod action_origin_principal;

/// Reads who made each recorded write, from the same origin rows.
#[path = "action_origin/actor_read.rs"]
pub(crate) mod action_origin_actor_read;

/// Reads the name of an agent's owner from another record of the same Workspace.
#[path = "action_origin/owner_name.rs"]
pub(crate) mod action_origin_owner_name;

/// Reads the stored origin rows; only this module reads the table.
#[path = "action_origin/read.rs"]
pub(crate) mod action_origin_read;

/// Stores and reads the origin rows; only this module touches the table.
#[path = "action_origin/store.rs"]
pub(crate) mod action_origin_store;

#[path = "tags/tags.rs"]
/// Provides reusable validated user-assigned labels.
pub(crate) mod tags;

/// Module containing route behavior for the product API server.
pub mod routes;

#[cfg(test)]
#[path = "migrations_tests/tests.rs"]
mod migrations_tests;

#[cfg(test)]
#[path = "api_service_tests.rs"]
mod service_tests;

#[cfg(test)]
#[path = "system_data/relations.rs"]
mod system_relations_tests;
