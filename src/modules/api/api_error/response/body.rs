use opentelemetry::trace::TraceContextExt;
use serde::Serialize;
use tracing::Span;
use tracing_opentelemetry::OpenTelemetrySpanExt;
use utoipa::ToSchema;

use super::{ErrorCode, Resource};

#[derive(Debug, Serialize, ToSchema)]
/// The body of every HTTP error answer.
pub(crate) struct ErrorResponse {
    /// Text for a person: what happened and what to do next.
    pub(crate) error: String,
    /// Stable code for programs.
    pub(crate) code: ErrorCode,
    /// Id that finds this request in the server logs. Give it to support.
    pub(crate) trace_id: String,
    /// The span of the request, for the server logs only.
    #[serde(skip)]
    pub(crate) span_id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// The kind of thing that was not found.
    pub(crate) resource: Option<Resource>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// Why the gate verdict is missing: `repository_not_linked` or `no_run`.
    pub(crate) reason: Option<ErrorCode>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// The repository that is not linked.
    pub(crate) repository: Option<String>,
}

impl ErrorResponse {
    /// Builds a body that carries the ids of the current request span.
    pub(crate) fn new(code: ErrorCode, error: impl Into<String>) -> Self {
        let span = Span::current();
        let context = span.context().span().span_context().clone();
        // Without trace export there is no trace id; a random one still ties the body to the log.
        let (trace_id, span_id) = if context.is_valid() {
            (context.trace_id().to_string(), context.span_id().to_string())
        } else {
            let span_id = span.id().map_or(0, |id| id.into_u64());
            (uuid::Uuid::new_v4().simple().to_string(), format!("{span_id:016x}"))
        };
        Self {
            error: error.into(),
            code,
            trace_id,
            span_id,
            resource: None,
            reason: None,
            repository: None,
        }
    }
}
