use std::{
    sync::{Arc, Mutex},
    time::Duration,
};

use opentelemetry::{
    trace::{SpanContext, SpanId, SpanKind, Status},
    InstrumentationScope,
};
use opentelemetry_sdk::{
    error::OTelSdkResult,
    logs::SdkLoggerProvider,
    trace::{BatchSpanProcessor, SpanData, SpanEvents, SpanExporter, SpanLinks},
};

use crate::telemetry::{guard::TelemetryGuard, web::WebSink};

/// An exporter that keeps the span names it gets.
#[derive(Clone, Debug, Default)]
struct Kept(Arc<Mutex<Vec<String>>>);

#[expect(
    clippy::missing_trait_methods,
    reason = "the test exporter only keeps names"
)]
impl SpanExporter for Kept {
    fn export(
        &self,
        batch: Vec<SpanData>,
    ) -> impl std::future::Future<Output = OTelSdkResult> + Send {
        self.0
            .lock()
            .expect("names")
            .extend(batch.into_iter().map(|span| span.name.into_owned()));
        std::future::ready(Ok(()))
    }
}

#[test]
fn dropping_the_guard_exports_the_queued_browser_spans() {
    let kept = Kept::default();
    let processor = BatchSpanProcessor::builder(kept.clone()).build();
    let sink = Arc::new(WebSink::new(
        processor,
        SdkLoggerProvider::builder().build(),
    ));
    let now = std::time::SystemTime::now();
    sink.span(SpanData {
        span_context: SpanContext::empty_context(),
        parent_span_id: SpanId::INVALID,
        parent_span_is_remote: false,
        span_kind: SpanKind::Internal,
        name: "queued".into(),
        start_time: now,
        end_time: now + Duration::from_millis(1),
        attributes: Vec::new(),
        dropped_attributes_count: 0,
        events: SpanEvents::default(),
        links: SpanLinks::default(),
        status: Status::Unset,
        instrumentation_scope: InstrumentationScope::builder("test").build(),
    });
    assert!(kept.0.lock().expect("names").is_empty());

    drop(TelemetryGuard {
        provider: None,
        logger: None,
        meter: None,
        web: Some(sink),
    });

    assert_eq!(*kept.0.lock().expect("names"), ["queued"]);
}
