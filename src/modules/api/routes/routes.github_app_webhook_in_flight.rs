use std::sync::{Arc, OnceLock};

use opentelemetry::{global, metrics::Counter};
use tokio::sync::{OwnedSemaphorePermit, Semaphore};
use tracing::Span;

use super::github_app_webhook_delivery::PullTarget;

// shortcut: a burst past 16 drops checks, upgrade to a queue when deliveries outrun GitHub.
/// Most webhook checks in flight at once.
const MAX_IN_FLIGHT: usize = 16;

/// Permits for webhook check tasks.
fn in_flight() -> &'static Arc<Semaphore> {
    static PERMITS: OnceLock<Arc<Semaphore>> = OnceLock::new();
    PERMITS.get_or_init(|| Arc::new(Semaphore::new(MAX_IN_FLIGHT)))
}

/// Counts webhook checks dropped because too many are in flight, so drops can be alerted on.
fn dropped_checks() -> &'static Counter<u64> {
    static DROPPED: OnceLock<Counter<u64>> = OnceLock::new();
    DROPPED.get_or_init(|| {
        global::meter("fideslayer-registry")
            .u64_counter("registry.github_app.webhook_check.dropped")
            .with_description("Webhook checks dropped because too many were in flight")
            .build()
    })
}

/// Takes a permit for one webhook check. With none free, the check is dropped: the span is
/// marked as an error, and the drop is logged and counted.
pub(crate) fn acquire(target: &PullTarget, span: &Span) -> Option<OwnedSemaphorePermit> {
    let permit = Arc::clone(in_flight()).try_acquire_owned().ok();
    if permit.is_none() {
        span.record("otel.status_code", "ERROR");
        dropped_checks().add(1, &[]);
        tracing::error!(
            parent: span,
            repository_id = %target.repository_id,
            sha = %target.head_sha,
            "webhook check dropped: too many checks in flight, this commit is not published"
        );
    }
    permit
}

#[cfg(test)]
#[path = "routes.github_app_webhook_in_flight_tests.rs"]
mod tests;
