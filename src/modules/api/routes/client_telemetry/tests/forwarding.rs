use axum::http::StatusCode;
use opentelemetry::{logs::Severity, trace::Status, Key};
use serde_json::json;

use super::support::{memory_sink, span, start, start_with};

#[tokio::test]
async fn the_server_sets_the_service_name_and_environment() {
    let variable = Some("deployment.environment=unit");
    let (sink, spans, logs) = temp_env::with_var("OTEL_RESOURCE_ATTRIBUTES", variable, memory_sink);
    let relay = start_with(sink, spans, logs).await;
    relay.post("test-token", &json!({"spans": [span()]})).await;

    let records = relay.logs.get_emitted_logs().expect("logs");
    let spans_resource = relay
        .spans
        .resource
        .lock()
        .expect("resource")
        .clone()
        .expect("set");
    for resource in [records[0].resource.as_ref(), &spans_resource] {
        let value = |key: &'static str| resource.get(&Key::from_static_str(key));
        assert_eq!(
            value("service.name").expect("name").as_str(),
            "fideslayer-web"
        );
        assert_eq!(
            value("deployment.environment").expect("env").as_str(),
            "unit"
        );
    }
}

#[tokio::test]
async fn a_failed_span_is_an_error_span_a_log_record_and_one_stdout_line() {
    let relay = start().await;
    let status = relay.post("test-token", &json!({"spans": [span()]})).await;
    assert_eq!(status, StatusCode::NO_CONTENT);

    let spans = relay.exported();
    assert_eq!(spans[0].status, Status::error("http_error"));
    assert_eq!(spans[0].events.events[0].name, "exception");
    let records = relay.logs.get_emitted_logs().expect("logs");
    let record = &records[0].record;
    assert_eq!(record.severity_number(), Some(Severity::Error));
    let context = record.trace_context().expect("trace context");
    assert_eq!(context.trace_id, spans[0].span_context.trace_id());
    assert_eq!(context.span_id, spans[0].span_context.span_id());
    let stdout = relay.stdout.text();
    assert_eq!(
        stdout.matches("client_telemetry_error").count(),
        1,
        "{stdout}"
    );
    assert!(stdout.contains("WARN"), "{stdout}");
    assert!(!stdout.contains("ERROR"), "{stdout}");
}

#[tokio::test]
async fn no_personal_data_is_forwarded() {
    let relay = start().await;
    relay.post("test-token", &json!({"spans": [span()]})).await;

    let forwarded = format!(
        "{:?}{:?}{}",
        relay.exported(),
        relay.logs.get_emitted_logs().expect("logs"),
        relay.stdout.text()
    );
    for private in [
        "private@example.test",
        "private-subject",
        "trusted-internal",
        "test-token",
    ] {
        assert!(!forwarded.contains(private), "{private} in {forwarded}");
    }
}
