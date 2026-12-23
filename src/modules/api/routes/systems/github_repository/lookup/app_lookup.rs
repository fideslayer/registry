use serde_json::json;

use crate::modules::api::service::{
    github_app_auth::GithubAppConfig, github_app_error::GithubError,
    github_app_http::{app_jwt, send_json},
    ApiError,
};

#[derive(Clone, Debug, serde::Serialize, utoipa::ToSchema)]
/// A GitHub repository that the App can read.
pub(crate) struct GithubRepositoryLookup {
    /// GitHub numeric repository identifier as a string, for example `"123456"`.
    pub(crate) repository_id: String,
    /// GitHub full repository name in `owner/name` form, as GitHub spells it.
    pub(crate) repository: String,
}

/// Reads one repository's id and full name through the App. `repository` must be `owner/name`.
// The installation token needs the repository id, which is what this call looks up, so the
// lookup mints one token scoped by name instead of using `installation_token`.
pub(crate) async fn lookup_repository(
    client: &reqwest::Client,
    app: Option<&GithubAppConfig>,
    repository: &str,
) -> Result<GithubRepositoryLookup, ApiError> {
    let app = app.ok_or(ApiError::GithubAppOff)?;
    let jwt = app_jwt(app).map_err(ApiError::Configuration)?;
    let installation = send_json(
        client
            .get(format!("{}/repos/{repository}/installation", app.api_url))
            .bearer_auth(&jwt),
    )
    .await
    .map_err(|error| lookup_error(&error))?;
    let installation_id = installation["id"]
        .as_u64()
        .ok_or_else(|| github_unavailable("installation response has no id"))?;
    let name = repository.split_once('/').map_or(repository, |(_, name)| name);
    let access = send_json(
        client
            .post(format!(
                "{}/app/installations/{installation_id}/access_tokens",
                app.api_url
            ))
            .bearer_auth(&jwt)
            .json(&json!({"repositories": [name], "permissions": {"metadata": "read"}})),
    )
    .await
    .map_err(|error| token_error(&error))?;
    let token = access["token"]
        .as_str()
        .ok_or_else(|| github_unavailable("access token response has no token"))?;
    let repo = send_json(
        client
            .get(format!("{}/repos/{repository}", app.api_url))
            .bearer_auth(token),
    )
    .await
    .map_err(|error| lookup_error(&error))?;
    let repository_id = repo["id"]
        .as_u64()
        .ok_or_else(|| github_unavailable("repository response has no id"))?;
    let full_name = repo["full_name"]
        .as_str()
        .ok_or_else(|| github_unavailable("repository response has no full_name"))?;
    Ok(GithubRepositoryLookup {
        repository_id: repository_id.to_string(),
        repository: full_name.to_string(),
    })
}

/// A 404 from GitHub means the repository is missing or the App is not installed on it.
/// Other failures keep GitHub's text out of the response: its URLs name other tenants' installations.
fn lookup_error(error: &GithubError) -> ApiError {
    if error.status == Some(404) {
        ApiError::RepositoryNotAvailable
    } else {
        github_unavailable("GitHub did not answer the lookup")
    }
}

/// GitHub answers 422 to a token request that names a repository the installation cannot read, so
/// that case is the same answer as a missing repository.
fn token_error(error: &GithubError) -> ApiError {
    if error.status == Some(422) {
        ApiError::RepositoryNotAvailable
    } else {
        lookup_error(error)
    }
}

/// Builds the error for a GitHub answer the lookup cannot use.
fn github_unavailable(message: &str) -> ApiError {
    ApiError::GithubUnavailable(message.to_string())
}
