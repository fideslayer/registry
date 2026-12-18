//! Lists the open pull requests of a linked repository and publishes the check of each head commit.
use std::sync::Arc;

use serde_json::{json, Value};

use super::super::system_github_repository::{load_link, SystemGithubRepository};
use crate::modules::api::service::{
    github_app_auth::GithubAppConfig,
    github_app_http::{app_jwt, send_json},
    github_app_token::installation_token,
    github_app_webhook_delivery::PullTarget,
    github_app_webhook_publish::publish_target,
    AppState,
};

// shortcut: publish_target drops a check beyond 16 in flight, so one change republishes at most 16 open pull requests; a repository with more keeps stale checks until its next push or run, upgrade to an awaited publish when that happens.
/// Most open pull requests republished per change.
pub(crate) const MAX_PULLS: usize = 16;

/// Maps the entries of a pull request list to publish targets, at most `MAX_PULLS`.
pub(crate) fn open_pull_targets(link: &SystemGithubRepository, pulls: &Value) -> Vec<PullTarget> {
    pulls
        .as_array()
        .into_iter()
        .flatten()
        .take(MAX_PULLS)
        .filter_map(|pull| {
            Some(PullTarget {
                repository_id: link.repository_id.clone(),
                repository: link.repository.clone(),
                pr_number: pull["number"].as_u64()?,
                head_sha: pull["head"]["sha"].as_str()?.to_string(),
            })
        })
        .collect()
}

/// Publishes each open pull request head of the linked repository. `Ok` with no GitHub call when unlinked.
pub(crate) async fn republish(
    state: &Arc<AppState>,
    system_id: &str,
    app: &GithubAppConfig,
) -> Result<(), String> {
    let db_state = Arc::clone(state);
    let id = system_id.to_string();
    let link = tokio::task::spawn_blocking(move || load_link(&db_state, &id))
        .await
        .map_err(|error| error.to_string())?
        .map_err(|error| error.to_string())?;
    let Some(link) = link else {
        return Ok(());
    };
    let repository_id = link
        .repository_id
        .parse::<u64>()
        .map_err(|error| error.to_string())?;
    let jwt = app_jwt(app)?;
    let token = installation_token(
        &state.client,
        &app.api_url,
        &jwt,
        &link.repository,
        repository_id,
        json!({"pull_requests": "read"}),
    )
    .await
    .map_err(|error| error.to_string())?;
    let url = format!(
        "{}/repos/{}/pulls?state=open&per_page={MAX_PULLS}",
        app.api_url, link.repository
    );
    let pulls = send_json(state.client.get(url).bearer_auth(token))
        .await
        .map_err(|error| error.to_string())?;
    for target in open_pull_targets(&link, &pulls) {
        publish_target(state, target, tracing::Span::current());
    }
    Ok(())
}
