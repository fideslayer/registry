//! Product API server for QA flows, runtime runs, reviews, and evidence.
//!
/// Module tree for the product API server.
pub mod modules;

/// Bounded graceful shutdown of the HTTP server.
pub mod shutdown;

/// Vendor-neutral structured logging and optional OTLP tracing.
pub mod telemetry;
