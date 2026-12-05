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

    #[test]
    fn missing_config_is_recorded_without_panic() {
        let span = tracing::info_span!(
            "github_webhook_check",
            otel.status_code = tracing::field::Empty
        );
        record_missing_config(&span);
    }
}
