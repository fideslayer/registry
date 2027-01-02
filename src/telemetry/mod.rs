//! Vendor-neutral OpenTelemetry setup for the Registry.

/// Propagates W3C trace context across Registry HTTP boundaries.
mod context;
/// Owns the telemetry providers and flushes them on shutdown.
pub mod guard;
/// Builds OTLP log export bridged from `tracing` events.
#[path = "export/logs.rs"]
mod logs;
/// Builds OTLP metric export, such as the dropped webhook check counter.
#[path = "export/metrics.rs"]
mod metrics;
/// Configures optional OTLP export and provider lifecycle.
pub mod otlp;
/// Builds the OTLP span exporter that the Registry and the relay share.
mod otlp_spans;
/// Warns once when a relayed export fails.
mod warned;
/// The log half of [`warned`].
#[path = "export/warned_logs.rs"]
mod warned_logs;
/// Exports the browser telemetry that the Registry relays.
pub(crate) mod web;

pub(crate) use context::{inject_current_context, trace_layer};
#[cfg(test)]
pub(crate) use warned::Warned;

#[cfg(test)]
mod tests;
