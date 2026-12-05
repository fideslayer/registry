use octocrab::models::webhook_events::WebhookEvent;

use super::github_app_webhook_commit::{commit_target, is_commit_action};
use super::github_app_webhook_fallback::fallback_target;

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

/// Maps the event name and raw body to a delivery. Only commit actions of pull requests name a target.
/// The body is parsed typed first. Only when that fails is it parsed again as a value.
pub(crate) fn classify(
    event: Option<&str>,
    delivery: &str,
    body: &[u8],
) -> Result<Delivery, String> {
    match event {
        Some("ping") => Ok(Delivery::Ping),
        Some("pull_request") => {
            match WebhookEvent::try_from_header_and_body("pull_request", body) {
                Ok(event) => commit_target(event),
                Err(error) => {
                    let value: serde_json::Value =
                        serde_json::from_slice(body).map_err(|error| error.to_string())?;
                    match value.get("action").and_then(serde_json::Value::as_str) {
                        None => Err("pull request event has no action".to_string()),
                        Some(action) if !is_commit_action(action) => Ok(Delivery::Ignore),
                        Some(_) => {
                            tracing::warn!(delivery, %error, "pull request event did not match the typed parse; reading its fields");
                            fallback_target(value)
                        }
                    }
                }
            }
        }
        _ => Ok(Delivery::Ignore),
    }
}

#[cfg(test)]
#[path = "routes.github_app_webhook_delivery_tests.rs"]
mod tests;
