//! Serves the GitHub Action gate: the verdict of a System's newest Runs for one commit.
//! The System comes from the path. The repository comes only from the verified token.

#[path = "systems.pr_validations.auth.rs"]
/// Verifies the GitHub Actions bearer token through Auth Service.
mod auth;
#[path = "systems.pr_validations.carry_over.rs"]
/// Reuses an approval from an earlier commit of the same pull request.
mod carry_over;
#[path = "systems.pr_validations.commit.rs"]
/// Verdict of one System for one exact commit.
mod commit;
#[path = "systems.pr_validations.controller.rs"]
/// HTTP handler for the pull request validation verdict.
pub(crate) mod controller;
#[path = "systems.pr_validations.sha.rs"]
/// Validates the pull request head commit id.
mod head_sha;
#[path = "systems.pr_validations.linked_system.rs"]
/// Loads the linked System once and reads the verdict of the exact commit.
mod linked_system;
#[path = "systems.pr_validations.not_applicable_read.rs"]
/// Finds the "not applicable" record that passes a commit.
mod not_applicable_read;
#[path = "systems.pr_validations.not_applicable.rs"]
/// Records "not applicable" for one pull request head commit.
pub(crate) mod not_applicable;
#[path = "systems.pr_validations.not_applicable_store.rs"]
/// Stores a "not applicable" record and sets the check.
mod not_applicable_store;
#[path = "systems.pr_validations.not_applicable_types.rs"]
/// Request and record types of the "not applicable" decision.
pub(crate) mod not_applicable_types;
#[path = "systems.pr_validations.not_applicable_view.rs"]
pub(crate) mod not_applicable_view;
#[path = "systems.pr_validations.pr_ref.rs"]
/// Reads the pull request number from the verified OIDC ref.
mod pr_ref;
#[path = "systems.pr_validations.service.rs"]
/// Verdict lookup for one System and commit.
pub(crate) mod service;
#[path = "systems.pr_validations.status.rs"]
/// Maps Run state and review decisions to gate verdicts.
mod status;
#[path = "systems.pr_validations.storage.rs"]
/// Run lookup for one repository identity and commit.
mod storage;

#[cfg(test)]
#[path = "systems.pr_validations_pr_ref_tests.rs"]
mod pr_ref_tests;

pub(crate) use controller::{__path_get_pr_validation, get_pr_validation};
pub(crate) use not_applicable::{__path_record_not_applicable, record_not_applicable};
pub(crate) use not_applicable_view::{__path_get_not_applicable, get_not_applicable};
pub(crate) use status::Verdict;

#[derive(Debug, serde::Deserialize, utoipa::IntoParams)]
#[into_params(parameter_in = Query)]
/// Query string that names the pull request head commit.
pub(crate) struct PrValidationQuery {
    /// Pull request head commit: 40 lowercase hexadecimal characters.
    pub(crate) sha: Option<String>,
}

#[derive(Debug, serde::Serialize, utoipa::ToSchema)]
/// Gate verdict for one System and commit.
pub(crate) struct PrValidation {
    /// Gate verdict. Only `approved` passes the gate.
    pub(crate) status: Verdict,
    /// Run that produced the verdict.
    pub(crate) run_id: String,
    /// Report location. Null until Registry has a web base URL setting.
    pub(crate) report_url: Option<String>,
    /// Why no flow applies, when a recorded "not applicable" decision passes the commit.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) not_applicable_reason: Option<String>,
}

impl PrValidation {
    /// A passing verdict for a commit with a recorded "not applicable" decision.
    pub(crate) const fn not_applicable(reason: String) -> Self {
        Self {
            status: Verdict::Approved,
            run_id: String::new(),
            report_url: None,
            not_applicable_reason: Some(reason),
        }
    }
}
