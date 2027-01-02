use serde::Deserialize;

#[path = "attributes.rs"]
/// Provides the fixed span attributes and failure fields.
mod attributes;
#[path = "validate.rs"]
/// Checks every string against its fixed list or pattern.
pub(crate) mod validate;

pub(crate) use attributes::{SpanAttributes, SpanError};

/// One batch of browser spans. Unknown fields are refused everywhere.
#[derive(Debug, Deserialize, utoipa::ToSchema)]
#[serde(deny_unknown_fields)]
pub(crate) struct TelemetryBatch {
    /// 1 to 32 spans.
    pub(crate) spans: Vec<ClientSpan>,
}

/// One finished browser span.
#[derive(Debug, Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct ClientSpan {
    /// Browser trace id: 32 hex characters, not zero.
    pub(crate) trace_id: String,
    /// Span id: 16 hex characters, not zero.
    pub(crate) span_id: String,
    /// Parent span id inside the same trace.
    #[serde(default)]
    pub(crate) parent_span_id: Option<String>,
    /// A span name from the fixed list.
    pub(crate) name: String,
    /// Start time; a value more than 1 hour old or 5 minutes ahead becomes the receive time.
    pub(crate) start_time_unix_ms: u64,
    /// Duration, at most 3600000.
    pub(crate) duration_ms: u32,
    /// Fixed attributes.
    #[serde(default)]
    pub(crate) attributes: SpanAttributes,
    /// Present on a failed span.
    #[serde(default)]
    pub(crate) error: Option<SpanError>,
}
