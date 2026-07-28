#[path = "api.service.rs"]
/// Module containing service behavior for the product API server.
pub mod service;

/// Module containing route behavior for the product API server.
pub mod routes;

#[cfg(test)]
#[path = "api_service_tests.rs"]
mod service_tests;
