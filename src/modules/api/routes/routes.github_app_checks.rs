use std::sync::{Arc, OnceLock};
use std::time::Duration;

use super::github_app_auth::{github_app_config, GithubAppConfig};
use super::github_app_http::{app_jwt, post_check_run};
use super::github_app_pending_check::pending_check;
use super::routes_settings_environment::run_page_link;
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

// shortcut: ordering is per process, upgrade to a DB advisory lock when replicas > 1
/// Serializes check-run publishes, so the verdict is read and posted in one order.
fn check_post_lock() -> &'static tokio::sync::Mutex<()> {
    static LOCK: OnceLock<tokio::sync::Mutex<()>> = OnceLock::new();
    LOCK.get_or_init(|| tokio::sync::Mutex::new(()))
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
    let Some(mut check) = check else {
        return Ok(());
    };
    check.run_url = run_page_link(state, &check.run_id);
    let jwt = app_jwt(app)?;
    post_check_run(&state.client, &app.api_url, &jwt, &check).await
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
        let _order = check_post_lock().lock().await;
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
mod tests {
    use super::linked_target;
    use crate::modules::api::service::systems_service::system_github_repository::SystemGithubRepository;

    #[test]
    fn run_naming_another_repository_posts_only_to_the_linked_repository() {
        let link = SystemGithubRepository {
            system_id: "system".to_string(),
            repository_id: "99".to_string(),
            repository: "owner/linked".to_string(),
        };
        assert_eq!(
            linked_target(&link, "99"),
            Some(("owner/linked".to_string(), 99))
        );
        assert_eq!(linked_target(&link, "100"), None);
    }
}
