use axum::http::{HeaderMap, StatusCode};
use hmac::{Hmac, KeyInit, Mac};
use opentelemetry::{
    trace::{SpanId, TracerProvider as _},
    Value,
};
use opentelemetry_sdk::trace::{InMemorySpanExporter, SdkTracerProvider, SpanData};
use sha2::Sha256;
use tracing_subscriber::layer::SubscriberExt;

use super::receive;

const FIXTURE: &str = include_str!("routes.github_app_webhook_pull_request_fixture.json");

/// Answers one delivery and returns its status and exported spans.
fn delivery_spans(
    event: &str,
    body: &[u8],
    signature: Option<&str>,
) -> (StatusCode, Vec<SpanData>) {
    let exporter = InMemorySpanExporter::default();
    let provider = SdkTracerProvider::builder()
        .with_simple_exporter(exporter.clone())
        .build();
    let subscriber = tracing_subscriber::registry()
        .with(tracing_opentelemetry::layer().with_tracer(provider.tracer("registry-test")));
    let mut headers = HeaderMap::new();
    headers.insert("x-github-delivery", "delivery-1".parse().expect("header"));
    headers.insert("x-github-event", event.parse().expect("header"));
    if let Some(signature) = signature {
        headers.insert("x-hub-signature-256", signature.parse().expect("header"));
    }
    let status = tracing::subscriber::with_default(subscriber, || {
        receive(Some("secret"), &headers, body, |_, _| {}).status()
    });
    provider.force_flush().expect("flush spans");
    (
        status,
        exporter.get_finished_spans().expect("finished spans"),
    )
}

fn named<'spans>(spans: &'spans [SpanData], name: &str) -> &'spans SpanData {
    spans.iter().find(|span| span.name == name).expect("span")
}

/// The attribute value with its type, so a string cannot pass for an integer.
fn attribute(span: &SpanData, key: &str) -> Option<Value> {
    span.attributes
        .iter()
        .find(|kv| kv.key.as_str() == key)
        .map(|kv| kv.value.clone())
}

#[test]
fn webhook_span_carries_the_http_route_method_and_status() {
    let (status, spans) = delivery_spans("ping", b"{}", None);
    let span = named(&spans, "github_webhook_check");
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    let expected = [
        ("http.route", Value::from("/github/webhook")),
        ("http.request.method", Value::from("POST")),
        ("http.response.status_code", Value::I64(401)),
    ];
    for (key, value) in expected {
        assert_eq!(attribute(span, key), Some(value), "{key}");
    }
    assert_eq!(attribute(span, "delivery"), None, "unsigned");
}

#[test]
fn background_publish_gets_its_own_span_linked_to_the_delivery() {
    let mut event: serde_json::Value = serde_json::from_str(FIXTURE).expect("fixture");
    event["action"] = "opened".into();
    event["pull_request"]["head"]["sha"] = "7e39d83fc6a99f2c6a02cc7637c4de8db50da6ca".into();
    let body = serde_json::to_vec(&event).expect("body");
    let mut mac = Hmac::<Sha256>::new_from_slice(b"secret").expect("key");
    mac.update(&body);
    let signature = format!("sha256={}", hex::encode(mac.finalize().into_bytes()));
    let (status, spans) = delivery_spans("pull_request", &body, Some(&signature));
    assert_eq!(status, StatusCode::ACCEPTED);
    let delivery = named(&spans, "github_webhook_check");
    let publish = named(&spans, "github_webhook_publish");
    assert_eq!(publish.parent_span_id, SpanId::INVALID, "root span");
    let linked = publish
        .links
        .iter()
        .any(|link| link.span_context.span_id() == delivery.span_context.span_id());
    assert!(linked, "publish span links the delivery span");
    assert_eq!(attribute(delivery, "delivery"), Some("delivery-1".into()));
    assert!(attribute(publish, "http.route").is_none(), "no HTTP");
}
