//! Vendor-neutral OpenTelemetry setup for the Registry.

/// Propagates W3C trace context across Registry HTTP boundaries.
mod context;
/// Configures optional OTLP export and provider lifecycle.
pub mod otlp;

pub(crate) use context::{inject_current_context, request_span};

#[cfg(test)]
mod tests;
