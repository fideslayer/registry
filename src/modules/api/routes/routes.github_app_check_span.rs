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

/// Passes the App settings through. Without them an accepted webhook posts no check, so the span
/// is marked as an error and the gap is logged in it.
pub(crate) fn require_app_config<T>(config: Option<T>, span: &Span) -> Option<T> {
    if config.is_none() {
        span.record("otel.status_code", "ERROR");
        tracing::error!(
            parent: span,
            "GitHub App config missing: webhook accepted but no check posted"
        );
    }
    config
}

/// Marks a publish span as an error and logs the failure.
pub(crate) fn record_failure(span: &Span, error: &str) {
    span.record("otel.status_code", "ERROR");
    tracing::error!(parent: span, %error, "GitHub App check run publish failed");
}

#[cfg(test)]
#[path = "routes.github_app_check_span_tests.rs"]
mod tests;
