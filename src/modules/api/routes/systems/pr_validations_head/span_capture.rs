//! Runs one GitHub App head lookup under an in-memory OpenTelemetry exporter.
use opentelemetry::trace::{TraceContextExt, TraceId, TracerProvider as _};
use opentelemetry::Value;
use opentelemetry_sdk::propagation::TraceContextPropagator;
use opentelemetry_sdk::trace::{InMemorySpanExporter, SdkTracerProvider, SpanData};
use tracing::Instrument;
use tracing_opentelemetry::OpenTelemetrySpanExt;
use tracing_subscriber::layer::SubscriberExt;

use crate::modules::api::service::github_app_auth::GithubAppConfig;
use crate::modules::api::service::github_app_pull_head::pull_request_head;

/// The lookup result, the caller's trace id and the exported `pull_request_head` span, if any.
pub(super) async fn traced_lookup(
    app: Option<&GithubAppConfig>,
) -> (Option<String>, TraceId, Option<SpanData>) {
    // The same propagator production installs (telemetry/otlp.rs), so other tests keep production behavior.
    opentelemetry::global::set_text_map_propagator(TraceContextPropagator::new());
    let exporter = InMemorySpanExporter::default();
    let provider = SdkTracerProvider::builder()
        .with_simple_exporter(exporter.clone())
        .build();
    let subscriber = tracing_subscriber::registry()
        .with(tracing_opentelemetry::layer().with_tracer(provider.tracer("registry-test")));
    // Thread-scoped: the current-thread test runtime polls the lookup on this thread.
    let _guard = tracing::subscriber::set_default(subscriber);
    let span = tracing::info_span!("carry_over");
    let trace_id = span.context().span().span_context().trace_id();
    let client = reqwest::Client::new();
    let result = pull_request_head(&client, app, "owner/name", "123", 7)
        .instrument(span)
        .await;
    provider.force_flush().expect("flush spans");
    let lookup_span = exporter
        .get_finished_spans()
        .expect("finished spans")
        .into_iter()
        .find(|span| span.name == "pull_request_head");
    (result, trace_id, lookup_span)
}

/// The value of one span attribute.
pub(super) fn attribute(span: &SpanData, key: &str) -> Option<Value> {
    span.attributes
        .iter()
        .find(|kv| kv.key.as_str() == key)
        .map(|kv| kv.value.clone())
}

/// The `pr_number` attribute of the first event at `level` whose message contains `text`.
pub(super) fn event_pr_number(span: &SpanData, level: &str, text: &str) -> Option<Value> {
    span.events
        .iter()
        .find(|event| {
            event.name.contains(text)
                && event
                    .attributes
                    .iter()
                    .any(|kv| kv.key.as_str() == "level" && kv.value.as_str() == level)
        })
        .and_then(|event| {
            event
                .attributes
                .iter()
                .find(|kv| kv.key.as_str() == "pr_number")
                .map(|kv| kv.value.clone())
        })
}

/// Whether the span has an event at `level` whose message contains `text`.
pub(super) fn has_event(span: &SpanData, level: &str, text: &str) -> bool {
    span.events.iter().any(|event| {
        event.name.contains(text)
            && event
                .attributes
                .iter()
                .any(|kv| kv.key.as_str() == "level" && kv.value.as_str() == level)
    })
}
