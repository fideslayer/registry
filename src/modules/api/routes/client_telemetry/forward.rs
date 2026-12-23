use opentelemetry::{
    trace::{Event, SpanContext, SpanId, SpanKind, Status, TraceFlags, TraceId, TraceState},
    InstrumentationScope, KeyValue,
};
use opentelemetry_sdk::trace::{SpanData, SpanEvents, SpanLinks};
use sha2::{Digest, Sha256};

#[path = "record/error_record.rs"]
/// Records a failed span in stdout and as an OTLP log.
mod error_record;
#[path = "record/span_fields.rs"]
/// Builds the times and attributes of a forwarded span.
mod span_fields;

use super::contracts::{validate::hex_id, ClientSpan};
use crate::telemetry::web::WebSink;

/// Binds a browser trace id to the verified caller, so no caller can write into another trace.
fn trace_id(subject: &str, browser: [u8; 16]) -> TraceId {
    let digest = Sha256::new()
        .chain_update(subject)
        .chain_update([0])
        .chain_update(browser)
        .finalize();
    let mut id = [0; 16];
    id.copy_from_slice(&digest[..16]);
    TraceId::from_bytes(id)
}

/// Sends one validated span, and its error record when it failed.
pub(super) fn forward(sink: Option<&WebSink>, span: &ClientSpan, subject: &str) {
    let (Some(browser), Some(span_id)) = (hex_id(&span.trace_id), hex_id(&span.span_id)) else {
        return;
    };
    let context = SpanContext::new(
        trace_id(subject, browser),
        SpanId::from_bytes(span_id),
        TraceFlags::SAMPLED,
        false,
        TraceState::default(),
    );
    let client_trace_id = hex::encode(browser);
    if span.error.is_some() {
        error_record::record(sink, span, &context, &client_trace_id);
    }
    let Some(sink) = sink else { return };
    let (start_time, end_time) = span_fields::times(span);
    let mut events = SpanEvents::default();
    let mut status = Status::Unset;
    if let Some(error) = &span.error {
        status = Status::error(error.code.clone());
        let attributes = vec![
            KeyValue::new("exception.type", error.kind.clone()),
            KeyValue::new("error.code", error.code.clone()),
        ];
        events.events.push(Event::new("exception", end_time, attributes, 0));
    }
    let parent = span.parent_span_id.as_deref().and_then(hex_id);
    sink.span(SpanData {
        span_context: context,
        parent_span_id: parent.map_or(SpanId::INVALID, SpanId::from_bytes),
        parent_span_is_remote: false,
        span_kind: span.attributes.method.as_ref().map_or(SpanKind::Internal, |_| SpanKind::Client),
        name: span.name.clone().into(),
        start_time,
        end_time,
        attributes: span_fields::attributes(&span.attributes, client_trace_id),
        dropped_attributes_count: 0,
        events,
        links: SpanLinks::default(),
        status,
        instrumentation_scope: InstrumentationScope::builder("fideslayer-web").build(),
    });
}
