#[path = "evidence.controller.rs"]
/// Module containing evidence controller behavior for the product API server.
pub mod controller;

#[path = "report/report.rs"]
/// Module containing evidence artifact report helpers for the product API server.
pub mod report;

#[path = "report_text/report_text.rs"]
/// Module containing evidence report text helpers for the product API server.
pub mod report_text;

#[path = "evidence.trace.rs"]
/// Module containing evidence trace helpers for the product API server.
pub mod trace;

#[path = "evidence.types.rs"]
/// Module containing evidence DTOs for the product API server.
pub mod types;

#[path = "comparison.types.rs"]
/// Module containing comparison DTOs for the product API server.
pub mod comparison_types;

#[path = "trace.types.rs"]
/// Module containing trace DTOs for the product API server.
pub mod trace_types;
