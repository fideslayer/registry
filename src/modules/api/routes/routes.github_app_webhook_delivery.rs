use octocrab::models::webhook_events::WebhookEvent;

use super::github_app_webhook_commit::{commit_target, is_commit_action, raw_action};

/// The pull request commit that a delivery names.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct PullTarget {
    /// GitHub numeric repository identifier, as text.
    pub(crate) repository_id: String,
    /// GitHub full repository name in `owner/name` form.
    pub(crate) repository: String,
    /// Pull request number.
    pub(crate) pr_number: u64,
    /// Pull request head commit.
    pub(crate) head_sha: String,
}

/// What one verified delivery asks the Registry to do.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Delivery {
    /// GitHub connectivity check.
    Ping,
    /// A pull request commit that needs a check.
    Commit(PullTarget),
    /// Any other event or action.
    Ignore,
}

/// Maps the event name and raw body to a delivery, using octocrab's typed webhook events.
pub(crate) fn classify(event: Option<&str>, body: &[u8]) -> Result<Delivery, String> {
    match event {
        Some("ping") => Ok(Delivery::Ping),
        Some("pull_request") => {
            match WebhookEvent::try_from_header_and_body("pull_request", body) {
                Ok(event) => commit_target(event),
                // A typed parse can fail on an action the Registry ignores. Such a body is still ignored.
                Err(error) => match raw_action(body) {
                    Some(action) if !is_commit_action(&action) => Ok(Delivery::Ignore),
                    _ => Err(error.to_string()),
                },
            }
        }
        _ => Ok(Delivery::Ignore),
    }
}

#[cfg(test)]
#[path = "routes.github_app_webhook_delivery_tests.rs"]
mod tests;
