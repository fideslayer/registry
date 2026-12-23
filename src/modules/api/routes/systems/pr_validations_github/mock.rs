//! Fake GitHub REST API for the App pull request head lookup. The key is a throwaway test key.
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

use axum::{extract::Request, http::StatusCode, Router};

use super::github_key::TEST_APP_KEY;
use super::github_routes::github_route;
use crate::modules::api::service::github_app_auth::GithubAppConfig;

/// Counts the fake servers, so each one has its own App id.
static NEXT_APP_ID: AtomicU64 = AtomicU64::new(1);

/// Starts a fake GitHub API. `head` is the PR head it reports, or `None` to fail that call.
pub(super) async fn github_app(head: Option<&'static str>) -> &'static GithubAppConfig {
    github_app_seen(head).await.0
}

/// Starts a fake GitHub API that also keeps the `traceparent` header of every request, or "missing".
pub(super) async fn github_app_seen(
    head: Option<&'static str>,
) -> (&'static GithubAppConfig, Arc<Mutex<Vec<String>>>) {
    github_app_expiring(head, "2099-01-01T00:00:00Z".to_string()).await
}

/// Like `github_app_seen`, with installation tokens that expire at `expires_at` (RFC 3339).
pub(super) async fn github_app_expiring(
    head: Option<&'static str>,
    expires_at: String,
) -> (&'static GithubAppConfig, Arc<Mutex<Vec<String>>>) {
    serve(
        head,
        expires_at,
        [StatusCode::OK, StatusCode::INTERNAL_SERVER_ERROR],
    )
    .await
}

/// Starts a fake GitHub whose `access_tokens` call answers `token` and whose pulls call answers `pull`.
pub(super) async fn github_app_failing(
    token: StatusCode,
    pull: StatusCode,
) -> &'static GithubAppConfig {
    github_app_failing_seen(token, pull).await.0
}

/// Like `github_app_failing`, and it also keeps the `traceparent` header of every request.
pub(super) async fn github_app_failing_seen(
    token: StatusCode,
    pull: StatusCode,
) -> (&'static GithubAppConfig, Arc<Mutex<Vec<String>>>) {
    serve(None, "2099-01-01T00:00:00Z".to_string(), [token, pull]).await
}

/// Serves the fake GitHub; `statuses` are the `access_tokens` answer and the failed pulls answer.
async fn serve(
    head: Option<&'static str>,
    expires_at: String,
    statuses: [StatusCode; 2],
) -> (&'static GithubAppConfig, Arc<Mutex<Vec<String>>>) {
    // Each fake server issues its own token, so a token evicted in one test cannot hit another.
    let id = NEXT_APP_ID.fetch_add(1, Ordering::Relaxed);
    let token = format!("installation-token-{id}");
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    let seen = Arc::new(Mutex::new(Vec::new()));
    let kept = Arc::clone(&seen);
    let router = Router::new().fallback(move |request: Request| {
        let kept = Arc::clone(&kept);
        let expires_at = expires_at.clone();
        let token = token.clone();
        async move {
            // A request without the header is kept as "missing", so a test failure names it.
            let traceparent = request
                .headers()
                .get("traceparent")
                .map_or("missing", |value| value.to_str().unwrap_or_default());
            kept.lock().unwrap().push(traceparent.to_string());
            github_route(&request, head, &expires_at, &token, statuses)
        }
    });
    tokio::spawn(async move { axum::serve(listener, router).await.unwrap() });
    let app = Box::leak(Box::new(GithubAppConfig {
        app_id: id.to_string(),
        private_key: TEST_APP_KEY.to_string(),
        api_url: format!("http://{address}"),
    }));
    (app, seen)
}
