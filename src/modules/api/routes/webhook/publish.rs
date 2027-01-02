use std::sync::Arc;
use std::time::Duration;

use tracing::Instrument;

use super::github_app_auth::{github_app_config, GithubAppConfig};
use super::github_app_check_lock::check_post_lock;
use super::github_app_check_span::{
    lookup_outcome, record_failure, require_app_config, within_limit, FailureKind,
};
use super::github_app_http::{app_jwt, post_check_body};
use super::github_app_webhook_delivery::PullTarget;
use super::github_app_webhook_in_flight::acquire;
use super::github_app_webhook_target::check_body_for;
use crate::modules::api::service::AppState;
use crate::shutdown::watched_task::watched;

/// Reads the check body in a blocking task, then posts it with the App. The verdict is read here,
/// so the caller runs it under the post lock of the commit.
async fn publish_locked(
    state: Arc<AppState>,
    target: PullTarget,
    app: &GithubAppConfig,
) -> Result<(), (FailureKind, String)> {
    let db_state = Arc::clone(&state);
    let span = tracing::Span::current();
    let check = lookup_outcome(
        tokio::task::spawn_blocking(move || span.in_scope(|| check_body_for(&db_state, &target)))
            .await,
    )?;
    let Some((repository, repository_id, body)) = check else {
        return Ok(());
    };
    let jwt = app_jwt(app).map_err(|error| (FailureKind::Sign, error))?;
    post_check_body(
        &state.client,
        &app.api_url,
        &jwt,
        &repository,
        repository_id,
        &body,
    )
    .await
    .map_err(|error| (FailureKind::Post, error))
}

/// Takes the post lock and publishes, all inside `limit`, so a stuck lock holder times out too.
pub(crate) async fn publish_attempt(
    state: Arc<AppState>,
    target: PullTarget,
    app: &GithubAppConfig,
    limit: Duration,
) -> Result<(), (FailureKind, String)> {
    within_limit(limit, async {
        let _order = check_post_lock(&target.repository_id, &target.head_sha)
            .lock()
            .await;
        publish_locked(state, target, app).await
    })
    .await
}

/// Posts the check in the background, under the commit's post lock and a 30 second timeout that
/// covers the wait for the lock. The span carries the delivery, repository and commit. A failure
/// marks the span as an error.
pub(crate) fn publish_target(state: &Arc<AppState>, target: PullTarget, span: tracing::Span) {
    let Some(app) = require_app_config(github_app_config(), &span) else {
        return;
    };
    let Some(permit) = acquire(&target, &span) else {
        return;
    };
    let state = Arc::clone(state);
    let failure_span = span.clone();
    let task = async move {
        let _permit = permit;
        let limit = Duration::from_secs(30);
        if let Err((kind, error)) = publish_attempt(state, target, app, limit).await {
            record_failure(&failure_span, kind, &error);
        }
    };
    tokio::spawn(watched("webhook check publish", task).instrument(span));
}
