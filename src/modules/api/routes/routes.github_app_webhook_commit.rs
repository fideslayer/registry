use octocrab::models::webhook_events::{
    payload::{PullRequestWebhookEventAction, WebhookEventPayload},
    WebhookEvent,
};

use super::github_app_webhook_delivery::{Delivery, PullTarget};

/// Accepts a 40 character lowercase hexadecimal commit id.
fn valid_head_sha(value: &str) -> bool {
    value.len() == 40
        && value
            .bytes()
            .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
}

/// Reads the `action` text of a body, whatever else the body holds.
pub(crate) fn raw_action(body: &[u8]) -> Option<String> {
    let value = serde_json::from_slice::<serde_json::Value>(body).ok()?;
    value.get("action")?.as_str().map(str::to_string)
}

/// Only these actions name a new head commit.
pub(crate) fn is_commit_action(action: &str) -> bool {
    matches!(
        action,
        "opened" | "synchronize" | "reopened" | "ready_for_review"
    )
}

/// Builds the commit target of a typed pull request event. Other events are ignored.
pub(crate) fn commit_target(event: WebhookEvent) -> Result<Delivery, String> {
    let WebhookEventPayload::PullRequest(payload) = event.specific else {
        return Ok(Delivery::Ignore);
    };
    if !matches!(
        payload.action,
        PullRequestWebhookEventAction::Opened
            | PullRequestWebhookEventAction::Synchronize
            | PullRequestWebhookEventAction::Reopened
            | PullRequestWebhookEventAction::ReadyForReview
    ) {
        return Ok(Delivery::Ignore);
    }
    let base_repo = payload
        .pull_request
        .base
        .repo
        .ok_or("pull request event has no base repository")?;
    let repository = base_repo
        .full_name
        .ok_or("pull request event has no repository full name")?;
    let head_sha = payload.pull_request.head.sha;
    if !valid_head_sha(&head_sha) {
        return Err("pull request head sha is not 40 lowercase hexadecimal characters".to_string());
    }
    Ok(Delivery::Commit(PullTarget {
        repository_id: base_repo.id.0.to_string(),
        repository,
        pr_number: payload.number,
        head_sha,
    }))
}
