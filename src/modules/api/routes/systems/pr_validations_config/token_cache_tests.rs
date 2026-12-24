//! Proves the GitHub App installation token is reused until shortly before it expires.
use jiff::{SignedDuration, Timestamp};

use super::github_mock::github_app_expiring;
use crate::modules::api::service::github_app_pull_head::pull_request_head;

const HEAD: &str = "0123456789abcdef0123456789abcdef01234567";

/// Runs two head lookups against one fake GitHub and returns the GitHub call count after each.
async fn calls_after_two_lookups(expires_at: String) -> (usize, usize) {
    let (app, seen) = github_app_expiring(Some(HEAD), expires_at).await;
    let client = reqwest::Client::new();
    let first = pull_request_head(&client, Some(app), "owner/name", "123", 7)
        .await
        .ok()
        .flatten();
    assert_eq!(first.as_deref(), Some(HEAD));
    let after_first = seen.lock().unwrap().len();
    let second = pull_request_head(&client, Some(app), "owner/name", "123", 7)
        .await
        .ok()
        .flatten();
    assert_eq!(second.as_deref(), Some(HEAD));
    let after_second = seen.lock().unwrap().len();
    (after_first, after_second)
}

#[tokio::test]
async fn second_head_lookup_reuses_the_installation_token() {
    let calls = calls_after_two_lookups("2099-01-01T00:00:00Z".to_string()).await;
    assert_eq!(calls, (3, 4), "the second lookup makes only the pulls call");
}

#[tokio::test]
async fn token_inside_the_safety_margin_is_not_reused() {
    let soon = Timestamp::now() + SignedDuration::from_mins(1);
    let calls = calls_after_two_lookups(soon.to_string()).await;
    assert_eq!(calls, (3, 6), "the second lookup fetches a new token");
}
