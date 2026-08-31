#[path = "contracts.rs"]
/// Provides safe client-auth diagnostic data contracts.
mod contracts;
#[path = "controller.rs"]
/// Provides the client-auth diagnostic HTTP endpoint.
mod controller;
#[path = "policy.rs"]
/// Provides credential and hostname admission policy.
mod policy;
#[path = "router.rs"]
/// Provides client-auth diagnostic route composition.
pub(crate) mod router;

pub(crate) use controller::{ingest_client_auth_diagnostic, MAX_DIAGNOSTIC_BODY_BYTES};
