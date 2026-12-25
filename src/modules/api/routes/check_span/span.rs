use tracing::Span;

/// The span of one Run check publish. Its repository and head sha are recorded once known.
pub(crate) fn run_publish_span(run_id: &str) -> Span {
    tracing::info_span!(
        "github_app_check_run",
        run_id = %run_id,
        repository_id = tracing::field::Empty,
        sha = tracing::field::Empty,
        http.request.method = tracing::field::Empty,
        http.response.status_code = tracing::field::Empty,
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

/// Which step of a check publish failed, so an operator can tell the causes apart in the logs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum FailureKind {
    /// The database read of the Run, link or verdict failed.
    Lookup,
    /// The blocking task that reads the database panicked or was cancelled.
    Task,
    /// The App JWT could not be signed, so no GitHub call ran.
    Sign,
    /// The App token or the GitHub check run call failed.
    Post,
    /// The publish did not finish in time. The wait for the post lock counts, for both publishers.
    Timeout,
}

/// Tags the result of a blocking database read: a failed task is `Task`, a failed read is `Lookup`.
pub(crate) fn lookup_outcome<T, E>(
    joined: Result<Result<T, E>, tokio::task::JoinError>,
) -> Result<T, (FailureKind, String)>
where
    E: ToString,
{
    match joined {
        Err(error) => Err((FailureKind::Task, error.to_string())),
        Ok(read) => read.map_err(|error| (FailureKind::Lookup, error.to_string())),
    }
}

/// Runs `work` for at most `limit`. A timeout becomes a `Timeout` failure.
pub(crate) async fn within_limit<F>(
    limit: std::time::Duration,
    work: F,
) -> Result<(), (FailureKind, String)>
where
    F: std::future::Future<Output = Result<(), (FailureKind, String)>>,
{
    tokio::time::timeout(limit, work).await.unwrap_or_else(|_| {
        Err((
            FailureKind::Timeout,
            format!("timed out after {} seconds", limit.as_secs()),
        ))
    })
}

/// Marks a publish span as an error and logs the failure under a message of its kind.
pub(crate) fn record_failure(span: &Span, kind: FailureKind, error: &str) {
    span.record("otel.status_code", "ERROR");
    let message = match kind {
        FailureKind::Lookup => "GitHub App check database lookup failed",
        FailureKind::Task => "GitHub App check lookup task panicked or was cancelled",
        FailureKind::Sign => "GitHub App JWT signing failed",
        FailureKind::Post => "GitHub App check run post failed",
        FailureKind::Timeout => "GitHub App check run publish timed out",
    };
    tracing::error!(parent: span, %error, "{message}");
}

#[cfg(test)]
#[path = "span_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "span_log_tests.rs"]
mod log_tests;
