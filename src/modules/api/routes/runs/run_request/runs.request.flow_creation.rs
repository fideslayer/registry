use serde::Deserialize;

use crate::modules::api::service::{
    systems_service::system_github_repository::{valid_repository_id, valid_repository_name},
    ApiError, EnvironmentRef,
};

#[derive(Debug, Deserialize, utoipa::ToSchema)]
/// Create-run-for-flow request data used by the product API server.
pub struct CreateRunForFlowRequest {
    /// Optional deployment Environment selected for this run. This chooses the
    /// application target under test; it does not select the agent execution layer.
    pub(crate) environment: Option<EnvironmentRef>,
    /// Optional GitHub pull request context recorded on the Run for PR validation.
    pub(crate) github: Option<RunGithubContext>,
}

#[derive(Clone, Debug, Deserialize, utoipa::ToSchema)]
/// GitHub pull request context that a Run records for PR validation lookups.
pub struct RunGithubContext {
    /// GitHub numeric repository identifier as a string.
    pub(crate) repository_id: String,
    /// GitHub full repository name in `owner/name` form.
    pub(crate) repository: String,
    /// Pull request number. Must be positive.
    #[schema(minimum = 1)]
    pub(crate) pr_number: u64,
    /// Pull request head commit: 40 lowercase hexadecimal characters.
    pub(crate) head_sha: String,
    /// Pull request title, shown on the gate verdict. At most 256 characters.
    #[schema(max_length = 256)]
    pub(crate) pr_title: Option<String>,
}

impl RunGithubContext {
    /// Rejects malformed GitHub context at the request boundary.
    pub(crate) fn validate(&self) -> Result<(), ApiError> {
        if !valid_repository_id(&self.repository_id) {
            return Err(ApiError::BadRequest(
                "github.repository_id must be a numeric GitHub repository id".to_string(),
            ));
        }
        if !valid_repository_name(&self.repository) {
            return Err(ApiError::BadRequest(
                "github.repository must be in owner/name form".to_string(),
            ));
        }
        if self.pr_number == 0 || i64::try_from(self.pr_number).is_err() {
            return Err(ApiError::BadRequest(
                "github.pr_number must be a positive integer".to_string(),
            ));
        }
        let sha = &self.head_sha;
        if sha.len() != 40
            || !sha
                .bytes()
                .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
        {
            return Err(ApiError::BadRequest(
                "github.head_sha must be 40 lowercase hex characters".to_string(),
            ));
        }
        if self.pr_title.as_ref().is_some_and(|title| title.chars().count() > 256) {
            return Err(ApiError::BadRequest(
                "github.pr_title must be at most 256 characters".to_string(),
            ));
        }
        if self
            .pr_title
            .as_ref()
            .is_some_and(|title| title.trim().is_empty() || title.chars().any(char::is_control))
        {
            return Err(ApiError::BadRequest(
                "github.pr_title must not be blank or contain control characters".to_string(),
            ));
        }
        Ok(())
    }
}
