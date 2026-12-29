#[path = "run_entry/runs.controller.rs"]
/// Module containing run list controller behavior for the product API server.
pub mod controller;

#[path = "run_entry/runs.lifecycle.controller.rs"]
/// Module containing run lifecycle controller behavior for the product API server.
pub mod lifecycle_controller;

#[path = "run_entry/runs.lifecycle.service.rs"]
/// Module containing run lifecycle application orchestration for the product API server.
pub mod lifecycle_service;

#[path = "run_entry/runs.service.rs"]
/// Module containing run request DTOs for the product API server.
pub mod service;

#[path = "run_startup/runs.startup.service.rs"]
/// Module containing run startup payload helpers for the product API server.
pub mod startup_service;

#[path = "run_status_service/runs.status.service.rs"]
/// Module containing run manager-status merge behavior for the product API server.
pub mod status_service;

#[path = "run_entry/runs.types.rs"]
/// Module containing run DTOs for the product API server.
pub mod types;
