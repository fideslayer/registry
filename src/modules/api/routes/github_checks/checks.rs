use std::sync::Arc;
use std::time::Duration;

use tracing::Instrument;

use super::github_app_auth::{github_app_config, GithubAppConfig};
use super::github_app_check_key::run_commit;
use super::github_app_check_lock::check_post_lock;
use super::github_app_check_span::{lookup_outcome, record_failure, run_publish_span, within_limit, FailureKind,
};
use super::github_app_http::{app_jwt, post_check_run};
use super::github_app_pending_check::pending_check;
use crate::modules::api::service::systems_service::system_github_repository::SystemGithubRepository;
use crate::shutdown::watched_task::watched;
use crate::modules::api::service::AppState;

/// Returns the linked repository name and id, only when the Run names the linked repository id.
/// The name comes from the System link, never from the Run request.
pub(crate) fn linked_target(
    link: &SystemGithubRepository,
    run_repository_id: &str,
) -> Option<(String, u64)> {
    if link.repository_id != run_repository_id {
        return None;
    }
    let repository_id = link.repository_id.parse::<u64>().ok()?;
    Some((link.repository.clone(), repository_id))
}

/// Reads the verdict and posts the check run for one Run. Runs under the publish lock.
async fn publish_locked(
    state: &Arc<AppState>,
    run_id: &str,
    app: &GithubAppConfig,
) -> Result<(), (FailureKind, String)> {
    let db_state = Arc::clone(state);
    let db_run_id = run_id.to_string();
    let check = lookup_outcome(
        tokio::task::spawn_blocking(move || pending_check(&db_state, &db_run_id)).await,
    )?;
    let Some(check) = check else {
        return Ok(());
    };
    let jwt = app_jwt(app).map_err(|error| (FailureKind::Sign, error))?;
    post_check_run(&state.client, &app.api_url, &jwt, &check)
        .await
        .map_err(|error| (FailureKind::Post, error))
}

/// Takes the post lock and publishes, all inside `limit`, so a stuck lock holder times out too.
pub(crate) async fn publish_attempt(
    state: &Arc<AppState>,
    run_id: &str,
    app: &GithubAppConfig,
    key: &(String, String),
    limit: Duration,
) -> Result<(), (FailureKind, String)> {
    within_limit(limit, async {
        let _order = check_post_lock(&key.0, &key.1).lock().await;
        publish_locked(state, run_id, app).await
    })
    .await
}

/// Publishes the `validation` check run for a Run as the `FidesLayer` App.
///
/// Does nothing unless the App settings are present. Lookups and GitHub calls run in a
/// background task, so neither a database read nor a GitHub failure slows the caller.
pub(crate) fn publish_pr_check(state: &Arc<AppState>, run_id: &str) {
    let Some(app) = github_app_config() else {
        return;
    };
    let state = Arc::clone(state);
    let run_id = run_id.to_string();
    let span = run_publish_span(&run_id);
    let failure = span.clone();
    let task = async move {
        let key = match run_commit(&state, &run_id).await {
            Ok(Some(key)) => key,
            Ok(None) => return,
            Err((kind, error)) => return record_failure(&failure, kind, &error),
        };
        failure.record("repository_id", key.0.as_str());
        failure.record("sha", key.1.as_str());
        let limit = Duration::from_secs(30);
        if let Err((kind, error)) = publish_attempt(&state, &run_id, app, &key, limit).await {
            record_failure(&failure, kind, &error);
        }
    };
    tokio::spawn(watched("run check publish", task).instrument(span));
}

#[cfg(test)]
#[path = "checks_tests.rs"]
mod tests;
