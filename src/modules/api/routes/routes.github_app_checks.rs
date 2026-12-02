use std::sync::Arc;

use super::github_app_auth::{app_jwt, github_app_config};
use super::github_app_http::post_check_run;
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

/// Publishes the `validation` check run for a Run as the `FidesLayer` App.
///
/// Does nothing unless the App settings are present. All lookups and GitHub calls run in a
/// background task, so neither a database read nor a GitHub failure slows the caller.
pub(crate) fn publish_pr_check(state: &Arc<AppState>, run_id: &str) {
    let Some(app) = github_app_config() else {
        return;
    };
    let state = Arc::clone(state);
    let run_id = run_id.to_string();
    tokio::spawn(async move {
        let check = match pending_check(&state, &run_id) {
            Ok(Some(check)) => check,
            Ok(None) => return,
            Err(error) => {
                tracing::warn!(%error, %run_id, "GitHub App check lookup failed");
                return;
            }
        };
        let result = match app_jwt(app) {
            Ok(jwt) => post_check_run(&state.client, &app.api_url, &jwt, &check).await,
            Err(error) => Err(error),
        };
        if let Err(error) = result {
            tracing::warn!(%error, run_id = %check.run_id, "GitHub App check run publish failed");
        }
    });
}

#[cfg(test)]
mod tests {
    use super::super::github_app_check_body::{check_run_body, PendingCheck};
    use super::linked_target;
    use crate::modules::api::service::systems_service::pr_validations::Verdict;
    use crate::modules::api::service::systems_service::system_github_repository::SystemGithubRepository;

    #[test]
    fn check_run_body_names_the_action_job_and_commit() {
        let sha = "0123456789abcdef0123456789abcdef01234567";
        let check = PendingCheck {
            repository: "owner/name".to_string(),
            repository_id: 1,
            head_sha: sha.to_string(),
            run_id: "run-1".to_string(),
            verdict: Verdict::Rejected,
        };
        let body = check_run_body(&check);
        assert_eq!(body["name"], "validation");
        assert_eq!(body["head_sha"], sha);
        assert_eq!(body["conclusion"], "failure");
        assert_eq!(body["external_id"], "run-1");
    }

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
