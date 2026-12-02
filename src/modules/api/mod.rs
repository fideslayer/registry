#[path = "api.service.rs"]
/// Module containing service behavior for the product API server.
pub mod service;

#[path = "api.migrations.rs"]
/// Module containing checked-in database migration behavior.
pub mod migrations;

#[path = "api.query.rs"]
/// Module containing the application query-builder boundary.
pub mod query;

#[path = "clock.rs"]
/// Provides the current time as Unix seconds and RFC 3339 text.
pub(crate) mod clock;

#[path = "tags.rs"]
/// Provides reusable validated user-assigned labels.
pub(crate) mod tags;

/// Module containing route behavior for the product API server.
pub mod routes;

#[cfg(test)]
#[path = "api_migrations_tests.rs"]
mod migrations_tests;

#[cfg(test)]
#[path = "api_service_tests.rs"]
mod service_tests;

#[cfg(test)]
#[path = "api_system_relations_tests.rs"]
mod system_relations_tests;
