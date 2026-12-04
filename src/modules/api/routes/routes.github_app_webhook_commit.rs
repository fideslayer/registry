use octocrab::models::webhook_events::{payload::WebhookEventPayload, WebhookEvent};

use super::github_app_webhook_delivery::{Delivery, PullTarget};

/// Accepts a 40 character lowercase hexadecimal commit id.
fn valid_head_sha(value: &str) -> bool {
    value.len() == 40
        && value
            .bytes()
            .all(|byte| byte.is_ascii_hexdigit() && !byte.is_ascii_uppercase())
}

/// Reads the `action` text of a body, whatever else the body holds.
pub(crate) fn raw_action(body: &[u8]) -> Option<String> {
    let value = serde_json::from_slice::<serde_json::Value>(body).ok()?;
    value.get("action")?.as_str().map(str::to_string)
}

/// Only these actions name a new head commit. The one list the Registry checks.
pub(crate) fn is_commit_action(action: &str) -> bool {
    matches!(
        action,
        "opened" | "synchronize" | "reopened" | "ready_for_review"
    )
}

/// Builds the commit target of a typed pull request event. The repository is the payload's top-level one.
pub(crate) fn commit_target(event: WebhookEvent) -> Result<Delivery, String> {
    let WebhookEventPayload::PullRequest(payload) = event.specific else {
        return Ok(Delivery::Ignore);
    };
    let repository = event
        .repository
        .ok_or("pull request event has no repository")?;
    let full_name = repository
        .full_name
        .ok_or("pull request event has no repository full name")?;
    target(
        repository.id.0,
        full_name,
        payload.number,
        payload.pull_request.head.sha,
    )
}

/// Checks the head sha and builds the commit target.
pub(crate) fn target(
    repository_id: u64,
    repository: String,
    pr_number: u64,
    head_sha: String,
) -> Result<Delivery, String> {
    if !valid_head_sha(&head_sha) {
        return Err("pull request head sha is not 40 lowercase hexadecimal characters".to_string());
    }
    Ok(Delivery::Commit(PullTarget {
        repository_id: repository_id.to_string(),
        repository,
        pr_number,
        head_sha,
    }))
}
