use tracing::Span;

/// The span of one Run check publish. Its repository and head sha are recorded once known.
pub(crate) fn run_publish_span(run_id: &str) -> Span {
    tracing::info_span!(
        "github_app_check_run",
        run_id = %run_id,
        repository_id = tracing::field::Empty,
        sha = tracing::field::Empty,
        otel.status_code = tracing::field::Empty,
    )
}

/// Logs that the App settings are missing, so an accepted webhook posts no check.
pub(crate) fn record_missing_config(span: &Span) {
    span.record("otel.status_code", "ERROR");
    tracing::error!(
        parent: span,
        "GitHub App config missing: webhook accepted but no check posted"
    );
}

/// Marks a publish span as an error and logs the failure.
pub(crate) fn record_failure(span: &Span, error: &str) {
    span.record("otel.status_code", "ERROR");
    tracing::error!(%error, "GitHub App check run publish failed");
}

#[cfg(test)]
mod tests {
    use super::record_missing_config;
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

    #[test]
    fn missing_config_is_logged_as_error() {
        let logs = Logs::default();
        let subscriber = tracing_subscriber::fmt()
            .without_time()
            .with_ansi(false)
            .with_writer(logs.clone())
            .finish();
        tracing::subscriber::with_default(subscriber, || {
            let span = tracing::info_span!(
                "github_webhook_check",
                otel.status_code = tracing::field::Empty
            );
            record_missing_config(&span);
        });
        let text = String::from_utf8(logs.0.lock().expect("log buffer").clone()).expect("utf8 log");
        assert!(
            text.lines().any(|line| line.starts_with("ERROR ")),
            "log level: {text}"
        );
        assert!(
            text.contains("otel.status_code=ERROR") || text.contains("otel.status_code=\"ERROR\""),
            "span status: {text}"
        );
        assert!(
            text.contains("GitHub App config missing: webhook accepted but no check posted"),
            "log message: {text}"
        );
    }
}
