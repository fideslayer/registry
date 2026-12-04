use std::sync::Arc;
use std::time::Duration;

use super::github_app_auth::{github_app_config, GithubAppConfig};
use super::github_app_check_lock::check_post_lock;
use super::github_app_http::{app_jwt, post_check_run};
use super::github_app_pending_check::pending_check;
use crate::modules::api::service::systems_service::system_github_repository::SystemGithubRepository;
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
) -> Result<(), String> {
    let db_state = Arc::clone(state);
    let db_run_id = run_id.to_string();
    let check = tokio::task::spawn_blocking(move || pending_check(&db_state, &db_run_id))
        .await
        .map_err(|error| error.to_string())?
        .map_err(|error| error.to_string())?;
    let Some(check) = check else {
        return Ok(());
    };
    let jwt = app_jwt(app)?;
    post_check_run(&state.client, &app.api_url, &jwt, &check).await
}

/// The repository id and head sha of a Run's check, read before the lock. `None` when it has none.
async fn check_key(state: &Arc<AppState>, run_id: &str) -> Option<(String, String)> {
    let db_state = Arc::clone(state);
    let db_run_id = run_id.to_string();
    let check = tokio::task::spawn_blocking(move || pending_check(&db_state, &db_run_id))
        .await
        .ok()?
        .ok()??;
    Some((check.repository_id.to_string(), check.head_sha))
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
    tokio::spawn(async move {
        let Some((repository_id, head_sha)) = check_key(&state, &run_id).await else {
            return;
        };
        let _order = check_post_lock(&repository_id, &head_sha).lock().await;
        let attempt = tokio::time::timeout(
            Duration::from_secs(30),
            publish_locked(&state, &run_id, app),
        );
        let outcome = attempt
            .await
            .unwrap_or_else(|_| Err("timed out after 30 seconds".to_string()));
        if let Err(error) = outcome {
            tracing::warn!(%error, %run_id, "GitHub App check run publish failed");
        }
    });
}

#[cfg(test)]
#[path = "routes.github_app_checks_tests.rs"]
mod tests;
