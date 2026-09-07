#![allow(clippy::pub_use, reason = "service module exports API entry types")]
include!("api.service_route_foundations.rs");
include!("api.service_domain_registrations.rs");
pub(crate) use run_suite_registrations::*;
#[path = "api.service_evidence_type_registrations.rs"]
/// Registers named evidence response-contract responsibilities.
mod evidence_type_registrations;
include!("api.service_workspace_registrations.rs");
#[cfg(test)]
#[path = "routes/runs/runs.lifecycle_openapi_tests.rs"]
/// Verifies documented response statuses for lifecycle Run operations.
mod runs_lifecycle_openapi_tests;
