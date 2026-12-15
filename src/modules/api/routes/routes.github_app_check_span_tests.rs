use super::{lookup_outcome, record_failure, require_app_config, FailureKind};

#[path = "routes.github_app_check_span_log_capture.rs"]
mod log_capture;
use log_capture::logged;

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
