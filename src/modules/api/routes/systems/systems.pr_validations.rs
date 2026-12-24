//! Serves the GitHub Action gate: the verdict of a System's newest Runs for one commit.
//! The System comes from the path. The repository comes only from the verified token.

#[path = "pr_validations_gate/auth.rs"]
/// Verifies the GitHub Actions bearer token through Auth Service.
mod auth;
#[path = "pr_validations_gate/carry_over.rs"]
/// Reuses an approval from an earlier commit of the same pull request.
mod carry_over;
#[path = "pr_validations_gate/commit_pull.rs"]
/// Finds the open pull request that has a commit as its head.
mod commit_pull;
#[path = "pr_validations_checks/coverage.rs"]
/// Coverage rows of a commit and the verdict "not covered".
mod coverage;
#[path = "pr_validations_commit/commit.rs"]
/// Verdict of one System for one exact commit.
mod commit;
#[path = "pr_validations_api/controller.rs"]
/// HTTP handler for the pull request validation verdict.
mod controller;
#[path = "pr_validations_commit/sha.rs"]
/// Validates the pull request head commit id.
mod head_sha;
#[path = "pr_validations_checks/linked_system.rs"]
/// Loads the linked System once and reads the verdict of the exact commit.
mod linked_system;
#[path = "pr_validations_checks/missing_runs.rs"]
/// Starts the Runs a plan needs and the commit lacks.
mod missing_runs;
#[path = "pr_validations_not_applicable/read.rs"]
/// Finds the "not applicable" record that passes a commit.
mod not_applicable_read;
#[path = "pr_validations_record/record.rs"]
/// Records "not applicable" for one pull request head commit.
mod not_applicable;
#[path = "pr_validations_record/store.rs"]
/// Stores a "not applicable" record and sets the check.
mod not_applicable_store;
#[path = "pr_validations_not_applicable/types.rs"]
/// Request and record types of the "not applicable" decision.
mod not_applicable_types;
#[path = "pr_validations_not_applicable/view.rs"]
pub(crate) mod not_applicable_view;
#[path = "pr_validations_identity/pr_ref.rs"]
/// Reads the pull request number from the verified OIDC ref.
mod pr_ref;
#[path = "pr_validations_identity/pull_request.rs"]
/// Pull request that a verdict's Run recorded.
mod pull_request;
#[path = "pr_validations_verdict/body.rs"]
/// Gate verdict response body.
mod verdict_body;
#[path = "pr_validations_api/service.rs"]
/// Verdict lookup for one System and commit.
pub(crate) mod service;
#[path = "pr_validations_state/status.rs"]
/// Maps Run state and review decisions to gate verdicts.
mod status;
#[path = "pr_validations_state/storage.rs"]
/// Run lookup for one repository identity and commit.
mod storage;
#[path = "pr_validations_not_applicable/view/record_repositories.rs"]
/// Repositories and the reason of one commit that "not applicable" records name.
mod record_repositories;

#[cfg(test)]
#[path = "pr_validations_identity/pr_ref_tests.rs"]
mod pr_ref_tests;

use axum::extract::Query;

pub(crate) use controller::{__path_get_pr_validation, get_pr_validation};
pub(crate) use missing_runs::{__path_start_missing_runs, start_missing_runs};
pub(crate) use not_applicable::{__path_record_not_applicable, record_not_applicable};
pub(crate) use not_applicable_view::{__path_get_not_applicable, get_not_applicable};
pub(crate) use status::Verdict;
pub(crate) use verdict_body::PrValidation;

#[derive(Debug, serde::Deserialize, utoipa::IntoParams)]
#[into_params(parameter_in = Query)]
/// Query string that names the pull request head commit.
pub(crate) struct PrValidationQuery {
    /// Pull request head commit: 40 lowercase hexadecimal characters.
    pub(crate) sha: Option<String>,
    /// GitHub numeric repository identifier. Send it when you know it. Without it the registry
    /// searches the linked repositories, and answers 400 when it cannot tell which one you mean:
    /// more than one has the commit, or more than five have no record of it and no single Run
    /// decides. A GitHub Actions token names its own repository, so this value is then ignored.
    /// Send `repository_hint` when you know the name and not the id.
    pub(crate) repository_id: Option<String>,
}

#[derive(Debug, Default, serde::Deserialize, utoipa::IntoParams)]
#[into_params(parameter_in = Query)]
/// Query string that hints the linked repository by its full name.
pub(crate) struct RepositoryHint {
    /// A hint: the linked repository that a page link names, as `owner/name`, case ignored. It can
    /// be old or typed by hand, so it proves nothing. Read only without `repository_id`, for a user
    /// caller. When it matches exactly one linked repository, the request is answered as with the
    /// id of that link. Else it is ignored, and the answer is the same as without it.
    pub(crate) repository_hint: Option<String>,
}

impl<State: Send + Sync> axum::extract::FromRequestParts<State> for RepositoryHint {
    type Rejection = std::convert::Infallible;

    fn from_request_parts(
        parts: &mut axum::http::request::Parts,
        _state: &State,
    ) -> impl std::future::Future<Output = Result<Self, Self::Rejection>> + Send {
        let hint = if let Ok(query) = Query::<Self>::try_from_uri(&parts.uri) {
            query.0
        } else {
            tracing::info!("the repository hint cannot be read; ignored");
            Self::default()
        };
        std::future::ready(Ok(hint))
    }
}
