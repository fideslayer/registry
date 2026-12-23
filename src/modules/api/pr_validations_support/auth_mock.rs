use super::pr_validations_test_support::{SHA, SYSTEM_ID};
use axum::{http::HeaderMap, http::StatusCode, routing::post, Json, Router};
use serde_json::{json, Value};

/// Answers the Auth Service routes that Registry calls during these tests.
pub(super) fn auth_routes() -> Router {
    Router::new()
        .route(
            "/v1/authorize",
            post(|headers: HeaderMap, Json(body): Json<Value>| async move {
                let bearer = headers
                    .get("authorization")
                    .and_then(|value| value.to_str().ok());
                // Auth Service refuses a token it cannot verify at all.
                if bearer == Some("Bearer gha-denied") {
                    return Err(StatusCode::UNAUTHORIZED);
                }
                // This token has permission on one System only.
                let allow = if bearer == Some("Bearer source-only") {
                    body["resource"]["resource_id"] == SYSTEM_ID
                } else {
                    matches!(
                        bearer,
                        Some("Bearer allowed" | "Bearer owner-token" | "Bearer stale-owner")
                    )
                };
                Ok(Json(json!({"allow": allow})))
            }),
        )
        .route("/v1/github-actions/verify", post(verify))
}

/// Verifies GitHub Actions tokens the way Auth Service does, and requires the service key.
async fn verify(headers: HeaderMap) -> Result<Json<Value>, StatusCode> {
    if !headers.contains_key("content-length") {
        return Err(StatusCode::LENGTH_REQUIRED);
    }
    let key = headers
        .get("x-auth-service-key")
        .and_then(|value| value.to_str().ok());
    if key != Some("registry-secret") {
        return Err(StatusCode::UNAUTHORIZED);
    }
    let bearer = headers
        .get("authorization")
        .and_then(|value| value.to_str().ok());
    let (repository, repository_id, git_ref, event_name) = match bearer {
        Some("Bearer gha-main") => ("owner/name", "123", "refs/pull/7/merge", "pull_request"),
        Some("Bearer gha-branch") => ("owner/name", "123", "refs/heads/main", "pull_request"),
        Some("Bearer gha-other") => ("owner/other", "456", "refs/pull/7/merge", "pull_request"),
        // A token whose run was not started by a pull_request event, yet whose ref names a pull request.
        Some("Bearer gha-push-ref") => ("owner/name", "123", "refs/pull/7/merge", "push"),
        _ => return Err(StatusCode::UNAUTHORIZED),
    };
    Ok(Json(json!({
        "repository": repository, "repository_id": repository_id,
        "repository_owner": "owner", "repository_owner_id": "1", "sha": SHA,
        "ref": git_ref, "event_name": event_name,
        "workflow_ref": "owner/name/.github/workflows/gate.yml@refs/heads/main",
        "run_id": "1"
    })))
}
