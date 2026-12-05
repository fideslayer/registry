use std::sync::{Arc, OnceLock};
use std::time::Duration;

use tokio::sync::Semaphore;
use tracing::Instrument;

use super::github_app_auth::{github_app_config, GithubAppConfig};
use super::github_app_check_lock::check_post_lock;
use super::github_app_check_span::record_missing_config;
use super::github_app_http::{app_jwt, post_check_body};
use super::github_app_webhook_delivery::PullTarget;
use super::github_app_webhook_target::check_body_for;
use crate::modules::api::service::AppState;

// shortcut: a burst past 16 drops checks, upgrade to a queue when deliveries outrun GitHub.
/// Most webhook checks in flight at once.
const MAX_IN_FLIGHT: usize = 16;

/// Permits for webhook check tasks.
fn in_flight() -> &'static Arc<Semaphore> {
    static PERMITS: OnceLock<Arc<Semaphore>> = OnceLock::new();
    PERMITS.get_or_init(|| Arc::new(Semaphore::new(MAX_IN_FLIGHT)))
}

/// Reads the check body in a blocking task, then posts it with the App. The verdict is read here,
/// so the caller runs it under the post lock of the commit.
async fn publish_locked(
    state: Arc<AppState>,
    target: PullTarget,
    app: &GithubAppConfig,
) -> Result<(), String> {
    let db_state = Arc::clone(&state);
    let span = tracing::Span::current();
    let check =
        tokio::task::spawn_blocking(move || span.in_scope(|| check_body_for(&db_state, &target)))
            .await
            .map_err(|error| error.to_string())?
            .map_err(|error| error.to_string())?;
    let Some((repository, repository_id, body)) = check else {
        return Ok(());
    };
    let jwt = app_jwt(app)?;
    post_check_body(
        &state.client,
        &app.api_url,
        &jwt,
        &repository,
        repository_id,
        &body,
    )
    .await
}

/// Posts the check in the background, under the commit's post lock and a 30 second timeout that
/// covers the wait for the lock. The span carries the delivery, repository and commit. A failure
/// marks the span as an error.
pub(crate) fn publish_target(state: &Arc<AppState>, target: PullTarget, span: tracing::Span) {
    let Some(app) = github_app_config() else {
        record_missing_config(&span);
        return;
    };
    let Ok(permit) = Arc::clone(in_flight()).try_acquire_owned() else {
        span.record("otel.status_code", "ERROR");
        tracing::error!(
            parent: &span,
            repository_id = %target.repository_id,
            sha = %target.head_sha,
            "webhook check dropped: too many checks in flight, this commit is not published"
        );
        return;
    };
    let state = Arc::clone(state);
    let failure_span = span.clone();
    let task = async move {
        let _permit = permit;
        let attempt = tokio::time::timeout(Duration::from_secs(30), async {
            let _order = check_post_lock(&target.repository_id, &target.head_sha)
                .lock()
                .await;
            publish_locked(state, target, app).await
        });
        let outcome = attempt
            .await
            .unwrap_or_else(|_| Err("timed out after 30 seconds".to_string()));
        if let Err(error) = outcome {
            failure_span.record("otel.status_code", "ERROR");
            tracing::error!(%error, "GitHub App webhook check publish failed");
        }
    };
    tokio::spawn(task.instrument(span));
}
