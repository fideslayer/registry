use super::{pull_request::PullRequest, Verdict};
use crate::modules::api::service::CoverageItem;

#[derive(Debug, serde::Serialize, utoipa::ToSchema)]
/// Gate verdict for one System and commit.
pub(crate) struct PrValidation {
    /// Gate verdict. Only `approved` passes the gate.
    pub(crate) status: Verdict,
    /// Run that produced the verdict.
    pub(crate) run_id: String,
    /// Run page link in the web app. Null when `WEB_APP_URL` is not set.
    pub(crate) report_url: Option<String>,
    /// Pull request of the Run that produced the verdict. Null when that Run has none,
    /// for example a manual Run, or when a recorded "not applicable" decision passes the commit.
    pub(crate) pull_request: Option<PullRequest>,
    /// Why no flow applies, when a recorded "not applicable" decision passes the commit.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) not_applicable_reason: Option<String>,
    /// What the pull request changes, what checked it, and the status. Absent for a Run without a plan.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub(crate) coverage: Vec<CoverageItem>,
    /// True when every changed area has a passing check with evidence or a recorded not-applicable
    /// decision. Null for a Run saved before plans existed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) coverage_complete: Option<bool>,
    /// Flows of this pull request whose newest Run is approved.
    pub(crate) flows_passed: u32,
    /// Flows of this pull request: the planned flows, or the flows checked when there is no plan.
    pub(crate) flows_total: u32,
    /// Required evidence that a passed step attaches, over the flows of this pull request.
    pub(crate) evidence_satisfied: u32,
    /// Evidence the flows of this pull request require.
    pub(crate) evidence_required: u32,
}

impl PrValidation {
    /// A passing verdict for a commit with a recorded "not applicable" decision.
    pub(crate) const fn not_applicable(reason: String) -> Self {
        Self {
            status: Verdict::Approved,
            run_id: String::new(),
            report_url: None,
            pull_request: None,
            not_applicable_reason: Some(reason),
            coverage: Vec::new(),
            coverage_complete: None,
            flows_passed: 0,
            flows_total: 0,
            evidence_satisfied: 0,
            evidence_required: 0,
        }
    }
}
