use super::{FailureKind, lookup_outcome, record_failure, require_app_config};
use std::sync::{Arc, Mutex};

/// Log writer that keeps the output in memory, so a test can read it.
#[derive(Clone, Default)]
struct Logs(Arc<Mutex<Vec<u8>>>);
impl<'writer> tracing_subscriber::fmt::MakeWriter<'writer> for Logs {
    type Writer = tracing_subscriber::fmt::writer::MutexGuardWriter<'writer, Vec<u8>>;
    fn make_writer(&'writer self) -> Self::Writer {
        self.0.make_writer()
    }
    fn make_writer_for(&'writer self, _meta: &tracing::Metadata<'_>) -> Self::Writer {
        self.make_writer()
    }
}

/// Runs `record` on a webhook check span and returns the log text. The log must be an error
/// inside the span, and the span must be marked as an error.
fn logged(record: impl FnOnce(&tracing::Span)) -> String {
    let logs = Logs::default();
    let subscriber = tracing_subscriber::fmt()
        .without_time()
        .with_ansi(false)
        .with_writer(logs.clone())
        .finish();
    tracing::subscriber::with_default(subscriber, || {
        let span = tracing::info_span!(
            "github_webhook_publish",
            delivery = %"delivery-1",
            repository_id = %"42",
            sha = %"abc123",
            otel.status_code = tracing::field::Empty
        );
        record(&span);
    });
    let text = String::from_utf8(logs.0.lock().expect("log buffer").clone()).expect("utf8 log");
    assert!(
        text.lines().any(|line| line.starts_with("ERROR ")),
        "log level: {text}"
    );
    assert!(
        text.contains("github_webhook_publish{"),
        "log in span: {text}"
    );
    for field in ["delivery=delivery-1", "repository_id=42", "sha=abc123"] {
        assert!(text.contains(field), "span field {field}: {text}");
    }
    assert!(
        text.contains("otel.status_code=ERROR") || text.contains("otel.status_code=\"ERROR\""),
        "span status: {text}"
    );
    text
}

#[test]
fn missing_config_is_logged_as_error() {
    let text = logged(|span| assert!(require_app_config(None::<()>, span).is_none()));
    assert!(
        text.contains("GitHub App config missing: webhook accepted but no check posted"),
        "log message: {text}"
    );
}

#[test]
fn each_failure_kind_has_its_own_message() {
    for (kind, message) in [
        (
            FailureKind::Lookup,
            "GitHub App check database lookup failed",
        ),
        (
            FailureKind::Task,
            "GitHub App check lookup task panicked or was cancelled",
        ),
        (FailureKind::Post, "GitHub App check run post failed"),
        (
            FailureKind::Timeout,
            "GitHub App check run publish timed out",
        ),
    ] {
        let text = logged(|span| record_failure(span, kind, "boom"));
        assert!(text.contains("error=boom"), "log message: {text}");
        assert!(text.contains(message), "{kind:?}: {text}");
    }
}

#[test]
fn present_config_passes_through() {
    let span = tracing::Span::none();
    assert_eq!(require_app_config(Some(7), &span), Some(7));
}

#[tokio::test]
async fn lookup_outcome_tags_a_failed_read_and_a_failed_task_apart() {
    let ok = tokio::spawn(async { Ok::<_, String>(1) }).await;
    assert_eq!(lookup_outcome(ok), Ok(1));
    let failed_read = tokio::spawn(async { Err::<u8, _>("db down".to_string()) }).await;
    assert_eq!(
        lookup_outcome(failed_read),
        Err((FailureKind::Lookup, "db down".to_string()))
    );
    let task = tokio::spawn(std::future::pending::<Result<u8, String>>());
    task.abort();
    let cancelled = task.await;
    assert_eq!(
        lookup_outcome(cancelled).map_err(|(kind, _)| kind),
        Err(FailureKind::Task)
    );
}
