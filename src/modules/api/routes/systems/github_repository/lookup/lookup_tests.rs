//! Repository lookup through the App: success, the shared not-found error, App off, and sign-in.
use super::super::system_delete_test_support::{fixture, SYSTEM_ID};
use crate::modules::api::service::systems_service::system_github_repository::lookup_repository;
use crate::modules::api::service::{github_app_auth::GithubAppConfig, ApiError};
use axum::{extract::Request, http::StatusCode, Json, Router};
use serde_json::{json, Value};

#[expect(
    clippy::duplicate_mod,
    reason = "the throwaway test key is shared with the verdict tests"
)]
#[path = "../../pr_validations_github/key.rs"]
mod github_key;

const REPOSITORY: &str = "owner/name";

/// Starts a fake GitHub. The installation call answers `installation`; the repository read answers `repo`.
async fn fake_github(installation: StatusCode, repo: StatusCode) -> &'static GithubAppConfig {
    fake_github_with_token(installation, StatusCode::CREATED, repo).await
}

/// Like `fake_github`, but the access-token call answers `token`.
async fn fake_github_with_token(
    installation: StatusCode,
    token: StatusCode,
    repo: StatusCode,
) -> &'static GithubAppConfig {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    let router = Router::new().fallback(move |request: Request| async move {
        let path = request.uri().path().to_string();
        if path.ends_with("/installation") {
            return (installation, Json(json!({"id": 9})));
        }
        if path == "/app/installations/9/access_tokens" {
            return (token, Json(json!({"token": "installation-token"})));
        }
        let authorized = request
            .headers()
            .get("authorization")
            .is_some_and(|value| value == "Bearer installation-token");
        if path == "/repos/owner/name" && authorized {
            return (repo, Json(json!({"id": 123, "full_name": "Owner/Name"})));
        }
        (StatusCode::NOT_FOUND, Json(Value::Null))
    });
    tokio::spawn(async move { axum::serve(listener, router).await.unwrap() });
    Box::leak(Box::new(GithubAppConfig {
        app_id: "1".to_string(),
        private_key: github_key::TEST_APP_KEY.to_string(),
        api_url: format!("http://{address}"),
    }))
}

#[tokio::test]
async fn lookup_returns_numeric_id_and_github_full_name() {
    let app = fake_github(StatusCode::OK, StatusCode::OK).await;
    let found = lookup_repository(&reqwest::Client::new(), Some(app), REPOSITORY)
        .await
        .expect("lookup");
    assert_eq!(found.repository_id, "123");
    assert_eq!(found.repository, "Owner/Name");
}

#[tokio::test]
async fn missing_and_uninstalled_repositories_give_the_same_error() {
    let client = reqwest::Client::new();
    let uninstalled = fake_github(StatusCode::NOT_FOUND, StatusCode::OK).await;
    let missing = fake_github(StatusCode::OK, StatusCode::NOT_FOUND).await;
    let uninstalled = lookup_repository(&client, Some(uninstalled), REPOSITORY)
        .await
        .unwrap_err();
    let missing = lookup_repository(&client, Some(missing), REPOSITORY)
        .await
        .unwrap_err();
    assert!(matches!(uninstalled, ApiError::RepositoryNotAvailable));
    assert_eq!(uninstalled.to_string(), missing.to_string());
}

#[tokio::test]
async fn app_off_is_a_clear_error() {
    let error = lookup_repository(&reqwest::Client::new(), None, REPOSITORY)
        .await
        .unwrap_err();
    assert_eq!(error.to_string(), "GitHub App is off");
}

/// Turns the lookup error into the HTTP status a caller sees.
fn status_of(error: ApiError) -> StatusCode {
    use axum::response::IntoResponse;
    error.into_response().status()
}

#[tokio::test]
async fn uninstalled_repository_answers_404() {
    let app = fake_github(StatusCode::NOT_FOUND, StatusCode::OK).await;
    let error = lookup_repository(&reqwest::Client::new(), Some(app), REPOSITORY)
        .await
        .unwrap_err();
    assert_eq!(status_of(error), StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn token_refusal_for_unreadable_repository_answers_404() {
    let app = fake_github_with_token(
        StatusCode::OK,
        StatusCode::UNPROCESSABLE_ENTITY,
        StatusCode::OK,
    )
    .await;
    let error = lookup_repository(&reqwest::Client::new(), Some(app), REPOSITORY)
        .await
        .unwrap_err();
    assert_eq!(status_of(error), StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn github_failure_answers_502_without_github_text() {
    let app = fake_github(StatusCode::INTERNAL_SERVER_ERROR, StatusCode::OK).await;
    let error = lookup_repository(&reqwest::Client::new(), Some(app), REPOSITORY)
        .await
        .unwrap_err();
    let message = error.to_string();
    assert!(
        !message.contains("http"),
        "GitHub URL text leaked: {message}"
    );
    assert_eq!(status_of(error), StatusCode::BAD_GATEWAY);
}

#[tokio::test]
async fn unusable_app_key_answers_500() {
    let app = Box::leak(Box::new(GithubAppConfig {
        app_id: "1".to_string(),
        private_key: "not a key".to_string(),
        api_url: "http://127.0.0.1:1".to_string(),
    }));
    let error = lookup_repository(&reqwest::Client::new(), Some(app), REPOSITORY)
        .await
        .unwrap_err();
    assert_eq!(status_of(error), StatusCode::INTERNAL_SERVER_ERROR);
}

#[tokio::test]
async fn app_off_answers_503() {
    let error = lookup_repository(&reqwest::Client::new(), None, REPOSITORY)
        .await
        .unwrap_err();
    assert_eq!(status_of(error), StatusCode::SERVICE_UNAVAILABLE);
}

#[tokio::test(flavor = "multi_thread")]
async fn lookup_requires_a_signed_in_user() {
    let (_state, base) = fixture().await;
    let url =
        format!("{base}/systems/{SYSTEM_ID}/github-repository/lookup?repository={REPOSITORY}");
    let response = reqwest::Client::new().get(url).send().await.unwrap();
    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
}
