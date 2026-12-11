//! Fake GitHub REST API for the App pull request head lookup. The key is a throwaway test key.
use std::sync::{Arc, Mutex};

use axum::{extract::Request, http::StatusCode, Json, Router};
use serde_json::{json, Value};

use super::github_key::TEST_APP_KEY;
use crate::modules::api::service::github_app_auth::GithubAppConfig;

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
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    let seen = Arc::new(Mutex::new(Vec::new()));
    let kept = Arc::clone(&seen);
    let router = Router::new().fallback(move |request: Request| {
        let kept = Arc::clone(&kept);
        let expires_at = expires_at.clone();
        async move {
            // A request without the header is kept as "missing", so a test failure names it.
            let traceparent = request
                .headers()
                .get("traceparent")
                .map_or("missing", |value| value.to_str().unwrap_or_default());
            kept.lock().unwrap().push(traceparent.to_string());
            github_route(&request, head, &expires_at)
        }
    });
    tokio::spawn(async move { axum::serve(listener, router).await.unwrap() });
    let app = Box::leak(Box::new(GithubAppConfig {
        app_id: "1".to_string(),
        private_key: TEST_APP_KEY.to_string(),
        api_url: format!("http://{address}"),
    }));
    (app, seen)
}

/// Answers the installation, token and pull request routes that the head lookup calls.
fn github_route(
    request: &Request,
    head: Option<&str>,
    expires_at: &str,
) -> (StatusCode, Json<Value>) {
    let path = request.uri().path();
    if path.ends_with("/installation") {
        return (StatusCode::OK, Json(json!({"id": 9})));
    }
    if path == "/app/installations/9/access_tokens" {
        return (
            StatusCode::OK,
            Json(json!({"token": "installation-token", "expires_at": expires_at})),
        );
    }
    let authorized = request
        .headers()
        .get("authorization")
        .is_some_and(|value| value == "Bearer installation-token");
    match head {
        Some(sha) if path.contains("/pulls/7") && authorized => {
            (StatusCode::OK, Json(json!({"head": {"sha": sha}})))
        }
        _ => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({"message": "unavailable"})),
        ),
    }
}
