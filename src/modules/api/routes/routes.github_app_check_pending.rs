use crate::modules::api::service::systems_route::PrGateApproval;
use crate::modules::api::service::systems_service::pr_validations::Verdict;

/// A check run that the verdict of one Run decides.
pub(crate) struct PendingCheck {
    /// GitHub full repository name in `owner/name` form, taken from the System link.
    pub(crate) repository: String,
    /// GitHub numeric repository identifier of the linked repository.
    pub(crate) repository_id: u64,
    /// Pull request head commit.
    pub(crate) head_sha: String,
    /// Run that produced the verdict, sent as the external id.
    pub(crate) run_id: String,
    /// Gate verdict to publish.
    pub(crate) verdict: Verdict,
    /// Whether the agent's result or a person approves, from the System.
    pub(crate) approval: PrGateApproval,
    /// `FidesLayer` run page link, when `WEB_APP_URL` is set.
    pub(crate) run_url: Option<String>,
}
