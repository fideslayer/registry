//! Proves the GitHub App installation token is reused until shortly before it expires, and that
//! it is minted once per key, scoped to its App id, pruned when expired and evicted on a 401.
use axum::http::StatusCode;
use jiff::{SignedDuration, Timestamp};
use reqwest::Client;
use serde_json::{json, Value};

use super::github_mock::{github_app_expiring, github_app_failing_seen};
use crate::modules::api::service::github_app_auth::GithubAppConfig;
use crate::modules::api::service::github_app_pull_head::pull_request_head;
use crate::modules::api::service::github_app_token::installation_token;
use crate::modules::api::service::github_app_token_cache::cache_holds;

const HEAD: &str = "0123456789abcdef0123456789abcdef01234567";

/// Runs two head lookups against one fake GitHub and returns the GitHub call count after each.
async fn calls_after_two_lookups(expires_at: String) -> (usize, usize) {
    let (app, seen) = github_app_expiring(Some(HEAD), expires_at).await;
    let client = reqwest::Client::new();
    let first = pull_request_head(&client, Some(app), "owner/name", "123", 7).await;
    assert_eq!(first.as_deref(), Some(HEAD));
    let after_first = seen.lock().unwrap().len();
    let second = pull_request_head(&client, Some(app), "owner/name", "123", 7).await;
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

fn read_pulls() -> Value {
    json!({"pull_requests": "read"})
}

#[tokio::test]
async fn unparsable_expires_at_is_minted_again_and_not_cached() {
    let calls = calls_after_two_lookups("not-a-time".to_string()).await;
    assert_eq!(
        calls,
        (3, 6),
        "a token without a parsable expires_at is minted again"
    );
    let (app, _seen) = github_app_expiring(Some(HEAD), "not-a-time".to_string()).await;
    let client = Client::new();
    installation_token(&client, app, "jwt", "owner/name", 7, read_pulls())
        .await
        .unwrap();
    assert!(!cache_holds(app, 7, &read_pulls()), "no cache entry for it");
}

#[tokio::test]
async fn expired_entry_is_pruned_on_the_next_mint() {
    let (expired, _) = github_app_expiring(Some(HEAD), "2000-01-01T00:00:00Z".to_string()).await;
    let (fresh, _) = github_app_expiring(Some(HEAD), "2099-01-01T00:00:00Z".to_string()).await;
    let client = Client::new();
    installation_token(&client, expired, "jwt", "owner/name", 7, read_pulls())
        .await
        .unwrap();
    assert!(
        cache_holds(expired, 7, &read_pulls()),
        "the expired entry is stored"
    );
    installation_token(&client, fresh, "jwt", "owner/name", 7, read_pulls())
        .await
        .unwrap();
    assert!(
        !cache_holds(expired, 7, &read_pulls()),
        "the next mint prunes it"
    );
    assert!(
        cache_holds(fresh, 7, &read_pulls()),
        "the new token is cached"
    );
}

#[tokio::test]
async fn concurrent_misses_mint_one_token() {
    let (app, seen) = github_app_expiring(Some(HEAD), "2099-01-01T00:00:00Z".to_string()).await;
    let client = Client::new();
    let mint = || installation_token(&client, app, "jwt", "owner/name", 7, read_pulls());
    let (first, second, third, fourth) = tokio::join!(mint(), mint(), mint(), mint());
    let first = first.unwrap();
    assert_eq!(second.unwrap(), first, "all four misses get the same token");
    assert_eq!(third.unwrap(), first, "all four misses get the same token");
    assert_eq!(fourth.unwrap(), first, "all four misses get the same token");
    let calls = seen.lock().unwrap().len();
    assert_eq!(
        calls, 2,
        "four concurrent misses make one installation and one token call"
    );
}

#[tokio::test]
async fn token_is_not_reused_across_app_ids() {
    let (app, seen) = github_app_expiring(Some(HEAD), "2099-01-01T00:00:00Z".to_string()).await;
    let other: &'static GithubAppConfig = Box::leak(Box::new(GithubAppConfig {
        app_id: "2".to_string(),
        private_key: app.private_key.clone(),
        api_url: app.api_url.clone(),
    }));
    let client = Client::new();
    installation_token(&client, app, "jwt", "owner/name", 7, read_pulls())
        .await
        .unwrap();
    installation_token(&client, other, "jwt", "owner/name", 7, read_pulls())
        .await
        .unwrap();
    let calls = seen.lock().unwrap().len();
    assert_eq!(calls, 4, "the second App id mints its own token");
}

#[tokio::test]
async fn revoked_token_is_evicted_on_401() {
    let (app, seen) = github_app_failing_seen(StatusCode::OK, StatusCode::UNAUTHORIZED).await;
    let client = Client::new();
    assert_eq!(
        pull_request_head(&client, Some(app), "owner/name", "123", 7).await,
        None
    );
    let after_first = seen.lock().unwrap().len();
    assert_eq!(
        pull_request_head(&client, Some(app), "owner/name", "123", 7).await,
        None
    );
    let after_second = seen.lock().unwrap().len();
    assert_eq!(
        (after_first, after_second),
        (3, 6),
        "the 401 evicts the token, so the second lookup mints again"
    );
}
