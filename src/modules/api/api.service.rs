#![allow(clippy::pub_use, reason = "service module exports API entry types")]
include!("service_wiring/route_foundations.rs");
include!("service_wiring/domain_registrations.rs");
#[path = "routes/runs/run_query_contracts/runs.query.rs"]
/// Provides typed contracts for Run listing query filters.
pub(crate) mod runs_query;
pub(crate) use run_suite_registrations::*;
#[path = "service_registrations/evidence_types.rs"]
/// Registers named evidence response-contract responsibilities.
mod evidence_type_registrations;
include!("service_registrations/workspace.rs");
include!("service_registrations/github_app.rs");
#[cfg(test)]
#[path = "routes/runs/run_lifecycle_tests/runs.lifecycle_openapi_tests.rs"]
/// Verifies documented response statuses for lifecycle Run operations.
mod runs_lifecycle_openapi_tests;
#[cfg(test)]
#[path = "routes/runs/run_list/runs.list_openapi_tests.rs"]
/// Verifies documented optional query filters for the Run listing operation.
mod runs_list_openapi_tests;
