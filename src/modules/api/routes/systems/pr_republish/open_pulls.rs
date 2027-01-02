//! Reads the open pull requests of one linked repository through the GitHub App.
use serde_json::{json, Value};

use super::super::super::system_github_repository::SystemGithubRepository;
use crate::modules::api::service::{
    github_app_auth::GithubAppConfig,
    github_app_http::{app_jwt, send_json},
    github_app_token::installation_token,
    github_app_webhook_delivery::PullTarget,
    AppState,
};

/// Open pull requests per page of the GitHub list, the largest page GitHub serves.
pub(crate) const PAGE_SIZE: usize = 100;

/// Maps the entries of one page of a pull request list to publish targets.
pub(crate) fn open_pull_targets(link: &SystemGithubRepository, pulls: &Value) -> Vec<PullTarget> {
    pulls
        .as_array()
        .into_iter()
        .flatten()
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

/// Fetches every open pull request of the repository as publish targets, one page at a time. A
/// short page is the last one, so no open pull request keeps a stale check.
pub(super) async fn fetch_open_pulls(
    state: &AppState,
    link: &SystemGithubRepository,
    app: &GithubAppConfig,
) -> Result<Vec<PullTarget>, String> {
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
    let mut targets = Vec::new();
    for page in 1.. {
        let url = format!(
            "{}/repos/{}/pulls?state=open&per_page={PAGE_SIZE}&page={page}",
            app.api_url, link.repository
        );
        let pulls = send_json(state.client.get(url).bearer_auth(&token))
            .await
            .map_err(|error| error.to_string())?;
        let count = pulls.as_array().map_or(0, Vec::len);
        targets.extend(open_pull_targets(link, &pulls));
        if count < PAGE_SIZE {
            break;
        }
    }
    Ok(targets)
}
