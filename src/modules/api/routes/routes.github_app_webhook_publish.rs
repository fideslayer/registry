use std::sync::Arc;
use std::time::Duration;

use tracing::Instrument;

use super::github_app_auth::{github_app_config, GithubAppConfig};
use super::github_app_http::{app_jwt, post_check_body};
use super::github_app_webhook_delivery::PullTarget;
use super::github_app_webhook_target::check_body_for;
use crate::modules::api::service::AppState;
use tokio::sync::Mutex;

/// Serializes webhook check posts. It is separate from the run lock, so a webhook burst cannot starve run publishes.
fn webhook_post_lock() -> &'static Mutex<()> {
    static LOCK: std::sync::OnceLock<Mutex<()>> = std::sync::OnceLock::new();
    LOCK.get_or_init(|| Mutex::new(()))
}

/// Reads the check body in a blocking task, then posts it with the App.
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

/// Posts the check in the background, under the webhook post lock and a timeout. The span
/// carries the delivery, repository and commit, so a failure is logged with its context.
pub(crate) fn publish_target(state: &Arc<AppState>, target: PullTarget, span: tracing::Span) {
    let Some(app) = github_app_config() else {
        return;
    };
    let state = Arc::clone(state);
    let task = async move {
        let _order = webhook_post_lock().lock().await;
        let attempt =
            tokio::time::timeout(Duration::from_secs(30), publish_locked(state, target, app));
        let outcome = attempt
            .await
            .unwrap_or_else(|_| Err("timed out after 30 seconds".to_string()));
        if let Err(error) = outcome {
            tracing::error!(%error, "GitHub App webhook check publish failed");
        }
    };
    tokio::spawn(task.instrument(span));
}
