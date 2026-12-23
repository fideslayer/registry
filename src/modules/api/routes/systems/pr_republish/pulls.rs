//! Publishes the check of each open pull request head in the repositories linked to a System.
use std::sync::Arc;
use std::time::Duration;

use super::super::system_github_repository::{load_links, SystemGithubRepository};
use crate::modules::api::service::{
    github_app_auth::GithubAppConfig, github_app_check_span::record_failure,
    github_app_webhook_publish::publish_attempt, AppState,
};

#[path = "open_pulls.rs"]
/// Reads the open pull requests of one linked repository.
mod open_pulls;
use open_pulls::fetch_open_pulls;
#[cfg(test)]
pub(crate) use open_pulls::{open_pull_targets, PAGE_SIZE};

/// Longest time one check publish may take, the same as for a webhook check.
const PUBLISH_LIMIT: Duration = Duration::from_secs(30);

/// Publishes each open pull request head of every linked repository. A failure in one repository
/// does not stop the others; the error names each repository that failed. `Ok` with no GitHub call
/// when unlinked.
pub(crate) async fn republish(
    state: &Arc<AppState>,
    system_id: &str,
    app: &GithubAppConfig,
) -> Result<(), String> {
    let db_state = Arc::clone(state);
    let id = system_id.to_string();
    let links = tokio::task::spawn_blocking(move || load_links(&db_state, &id))
        .await
        .map_err(|error| error.to_string())?
        .map_err(|error| error.to_string())?;
    let mut failures = Vec::new();
    for link in links {
        if let Err(error) = republish_repository(state, &link, app).await {
            failures.push(format!("{}: {error}", link.repository));
        }
    }
    if failures.is_empty() {
        Ok(())
    } else {
        Err(failures.join("; "))
    }
}

/// Publishes each open pull request head of one repository, one after the other. The webhook
/// publisher drops a check when too many are in flight, so this waits for each check instead.
pub(super) async fn republish_repository(
    state: &Arc<AppState>,
    link: &SystemGithubRepository,
    app: &GithubAppConfig,
) -> Result<(), String> {
    for target in fetch_open_pulls(state, link, app).await? {
        let published = publish_attempt(Arc::clone(state), target, app, PUBLISH_LIMIT).await;
        if let Err((kind, error)) = published {
            record_failure(&tracing::Span::current(), kind, &error);
        }
    }
    Ok(())
}
