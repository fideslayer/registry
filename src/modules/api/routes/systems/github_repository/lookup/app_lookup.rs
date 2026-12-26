use serde_json::json;

use crate::modules::api::service::{
    github_app_auth::GithubAppConfig,
    github_app_error::GithubError,
    github_app_http::{app_jwt, send_json},
    github_app_token::installation_token,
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

/// Reads one linked repository's full name through the App and checks its id. The caller has already
/// proven that the repository belongs to its own workspace, so this call names no other tenant.
/// `repository` must be `owner/name`; `repository_id` is the id that the workspace link stores.
pub(crate) async fn lookup_linked_repository(
    client: &reqwest::Client,
    app: Option<&GithubAppConfig>,
    repository: &str,
    repository_id: u64,
) -> Result<GithubRepositoryLookup, ApiError> {
    let app = app.ok_or(ApiError::GithubAppOff)?;
    let jwt = app_jwt(app).map_err(ApiError::Configuration)?;
    // The installation token is cached per repository id, so repeated lookups do not mint a token each time.
    let token = installation_token(
        client,
        &app.api_url,
        &jwt,
        repository,
        repository_id,
        json!({"metadata": "read"}),
    )
    .await
    .map_err(|error| token_error(&error))?;
    let repo = send_json(
        client
            .get(format!("{}/repos/{repository}", app.api_url))
            .bearer_auth(token),
    )
    .await
    .map_err(|error| lookup_error(&error))?;
    let returned_id = repo["id"]
        .as_u64()
        .ok_or_else(|| github_unavailable("repository response has no id"))?;
    if returned_id != repository_id {
        return Err(ApiError::RepositoryNotAvailable);
    }
    let full_name = repo["full_name"]
        .as_str()
        .ok_or_else(|| github_unavailable("repository response has no full_name"))?;
    Ok(GithubRepositoryLookup {
        repository_id: returned_id.to_string(),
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
    ApiError::GithubLookupFailed(message.to_string())
}
