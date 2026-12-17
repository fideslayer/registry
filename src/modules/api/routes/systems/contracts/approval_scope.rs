use serde::{Deserialize, Serialize};

#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Deserialize, Serialize, utoipa::ToSchema,
)]
#[serde(rename_all = "snake_case")]
/// What one approved run covers: the head commit, or the whole pull request.
pub(crate) enum ApprovalScope {
    /// Each new commit needs its own approved run.
    #[default]
    HeadCommit,
    /// One approved run of the pull request covers its later commits.
    PullRequest,
}

impl ApprovalScope {
    /// Parses a request value. Any other value is a bad request.
    pub(crate) fn parse(value: &str) -> Result<Self, crate::modules::api::service::ApiError> {
        match value {
            "head_commit" => Ok(Self::HeadCommit),
            "pull_request" => Ok(Self::PullRequest),
            _ => Err(crate::modules::api::service::ApiError::BadRequest(
                "approval_scope must be head_commit or pull_request".to_string(),
            )),
        }
    }

    /// Maps the scope to the stored `dismiss_stale_approvals` flag.
    pub(crate) const fn dismisses_stale_approvals(self) -> bool {
        matches!(self, Self::HeadCommit)
    }

    /// Maps the stored `dismiss_stale_approvals` flag to a scope.
    pub(crate) const fn from_dismisses_stale_approvals(dismiss: bool) -> Self {
        if dismiss {
            Self::HeadCommit
        } else {
            Self::PullRequest
        }
    }
}
