//! Vendor-neutral OpenTelemetry setup for the Registry.

/// Propagates W3C trace context across Registry HTTP boundaries.
mod context;
/// Owns the telemetry providers and flushes them on shutdown.
pub mod guard;
/// Builds OTLP log export bridged from `tracing` events.
mod logs;
/// Builds OTLP metric export, such as the dropped webhook check counter.
mod metrics;
/// Configures optional OTLP export and provider lifecycle.
pub mod otlp;

pub(crate) use context::{inject_current_context, trace_layer};

#[cfg(test)]
mod tests;

#[cfg(test)]
mod request_span_tests;

#[cfg(test)]
mod request_span_parent_tests;

#[cfg(test)]
mod request_span_non_error_status_tests;
