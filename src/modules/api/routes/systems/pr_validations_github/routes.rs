//! Routes of the fake GitHub REST API that the App pull request head lookup calls.
use axum::{extract::Request, http::StatusCode, Json};
use serde_json::{json, Value};

/// Answers the installation, token and pull request routes that the head lookup calls.
pub(super) fn github_route(
    request: &Request,
    head: Option<&str>,
    expires_at: &str,
    [token, pull]: [StatusCode; 2],
) -> (StatusCode, Json<Value>) {
    let path = request.uri().path();
    if path == "/repos/owner/not-installed/installation" {
        return (StatusCode::NOT_FOUND, Json(json!({"message": "Not Found"})));
    }
    if path.ends_with("/installation") {
        return (StatusCode::OK, Json(json!({"id": 9})));
    }
    if path == "/app/installations/9/access_tokens" {
        return (
            token,
            Json(json!({"token": "installation-token", "expires_at": expires_at})),
        );
    }
    let authorized = request
        .headers()
        .get("authorization")
        .is_some_and(|value| value == "Bearer installation-token");
    // The open pull request list, one PR number 7 at the given head.
    if path.ends_with("/pulls") {
        return match head {
            Some(sha) if authorized => (
                StatusCode::OK,
                Json(json!([{"number": 7, "state": "open", "head": {"sha": sha}}])),
            ),
            _ => (pull, Json(json!({"message": "unavailable"}))),
        };
    }
    match head {
        Some(sha) if path.contains("/pulls/7") && authorized => {
            (StatusCode::OK, Json(json!({"head": {"sha": sha}})))
        }
        _ => (pull, Json(json!({"message": "unavailable"}))),
    }
}
