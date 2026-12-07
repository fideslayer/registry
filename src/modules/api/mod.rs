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

#[path = "action_origin.rs"]
/// Records and reads how each Run, Run review and Report write arrived.
// shortcut: no write path calls this module until the caller parts land; remove this expectation there.
#[cfg_attr(
    not(test),
    expect(
        dead_code,
        reason = "no write path calls it until the caller parts land"
    )
)]
pub(crate) mod action_origin;

/// Maps verified gateway principals to write origins.
#[path = "action_origin_principal.rs"]
// shortcut: no write path calls this module until the caller parts land; remove this expectation there.
#[cfg_attr(
    not(test),
    expect(
        dead_code,
        reason = "no write path calls it until the caller parts land"
    )
)]
pub(crate) mod action_origin_principal;

/// Reads the stored origin rows; only this module reads the table.
#[path = "action_origin_read.rs"]
// shortcut: no write path calls this module until the caller parts land; remove this expectation there.
#[cfg_attr(
    not(test),
    expect(
        dead_code,
        reason = "no write path calls it until the caller parts land"
    )
)]
pub(crate) mod action_origin_read;

/// Stores and reads the origin rows; only this module touches the table.
#[path = "action_origin_store.rs"]
// shortcut: no write path calls this module until the caller parts land; remove this expectation there.
#[cfg_attr(
    not(test),
    expect(
        dead_code,
        reason = "no write path calls it until the caller parts land"
    )
)]
pub(crate) mod action_origin_store;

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
