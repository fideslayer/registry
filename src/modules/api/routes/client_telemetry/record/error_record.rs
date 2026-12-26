use opentelemetry::{
    logs::{AnyValue, LogRecord, Logger, LoggerProvider, Severity},
    trace::SpanContext,
};

use super::super::contracts::ClientSpan;
use crate::telemetry::web::{WebSink, STDOUT_TARGET};

/// Writes the error once to stdout and once to the web log export.
pub(super) fn record(
    sink: Option<&WebSink>,
    span: &ClientSpan,
    context: &SpanContext,
    client_trace_id: &str,
) {
    let Some(error) = &span.error else { return };
    let attributes = &span.attributes;
    // No parent: the event must not mark the Registry's own request span as failed.
    // WARN: a browser fault is not a fault of the Registry.
    tracing::warn!(
        target: STDOUT_TARGET,
        parent: None,
        event = "client_telemetry_error",
        error_code = %error.code,
        error_type = %error.kind,
        http_method = attributes.method.as_deref(),
        http_status = attributes.status,
        http_route = attributes.route.as_deref(),
        client_trace_id,
        trace_id = %context.trace_id(),
        span_id = %context.span_id(),
        "browser error"
    );
    let Some(sink) = sink else { return };
    let logger = sink.logs().logger("fideslayer-web");
    let mut log = logger.create_log_record();
    log.set_severity_number(Severity::Error);
    log.set_severity_text("ERROR");
    log.set_body(AnyValue::from("client_telemetry_error"));
    log.set_trace_context(context.trace_id(), context.span_id(), Some(context.trace_flags()));
    log.add_attribute("error.code", error.code.clone());
    log.add_attribute("error.type", error.kind.clone());
    log.add_attribute("client.trace_id", client_trace_id.to_string());
    if let Some(method) = &attributes.method {
        log.add_attribute("http.request.method", method.clone());
    }
    if let Some(status) = attributes.status {
        log.add_attribute("http.response.status_code", i64::from(status));
    }
    if let Some(route) = &attributes.route {
        log.add_attribute("http.route", route.clone());
    }
    logger.emit(log);
}
