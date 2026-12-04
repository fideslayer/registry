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

/// Marks a publish span as an error and logs the failure.
pub(crate) fn record_failure(span: &Span, error: &str) {
    span.record("otel.status_code", "ERROR");
    tracing::error!(%error, "GitHub App check run publish failed");
}
