use serde::Deserialize;

use super::github_app_webhook_commit::target;
use super::github_app_webhook_delivery::Delivery;

/// The four fields the Registry needs from a pull request delivery.
#[derive(Deserialize)]
struct Fallback {
    /// The payload's top-level repository.
    repository: FallbackRepository,
    /// Pull request number.
    number: u64,
    /// The pull request, of which only the head is read.
    pull_request: FallbackPull,
}

/// The repository identifier and name.
#[derive(Deserialize)]
struct FallbackRepository {
    /// Numeric repository identifier.
    id: u64,
    /// Repository name in `owner/name` form.
    full_name: String,
}

/// The pull request head.
#[derive(Deserialize)]
struct FallbackPull {
    /// Head of the pull request.
    head: FallbackHead,
}

/// The head commit.
#[derive(Deserialize)]
struct FallbackHead {
    /// Head commit id.
    sha: String,
}

/// Reads the target of a commit action when the typed parse rejects the body. Real deliveries are not dropped.
pub(crate) fn fallback_target(value: serde_json::Value) -> Result<Delivery, String> {
    let fields: Fallback = serde_json::from_value(value).map_err(|error| error.to_string())?;
    target(
        fields.repository.id,
        fields.repository.full_name,
        fields.number,
        fields.pull_request.head.sha,
    )
}

#[cfg(test)]
#[path = "routes.github_app_webhook_fallback_tests.rs"]
mod tests;
