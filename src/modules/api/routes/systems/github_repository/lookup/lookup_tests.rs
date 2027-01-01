//! Repository lookup through the App: success, the shared not-found error, App off, and sign-in.
use super::super::system_delete_test_support::{fixture, SYSTEM_ID};
use crate::modules::api::service::systems_service::system_github_repository::{
    load_workspace_link_by_name, lookup_linked_repository,
};
use crate::modules::api::service::{github_app_auth::GithubAppConfig, ApiError, AppState};
use axum::{extract::Request, http::StatusCode, Json, Router};
use serde_json::{json, Value};

#[expect(
    clippy::duplicate_mod,
    reason = "the throwaway test key is shared with the verdict tests"
)]
#[path = "../../pr_validations_github/key.rs"]
mod github_key;

const REPOSITORY: &str = "owner/name";
/// Repository id that the workspace link stores for `REPOSITORY`; the fake GitHub answers this id.
const REPOSITORY_ID: u64 = 123;
/// A System of another workspace, which links a private repository of its own tenant.
const OTHER_SYSTEM_ID: &str = "00000000-0000-0000-0000-000000000002";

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
    let found = lookup_linked_repository(
        &reqwest::Client::new(),
        Some(app),
        REPOSITORY,
        REPOSITORY_ID,
    )
    .await
    .expect("lookup");
    assert_eq!(found.repository_id, "123");
    assert_eq!(found.repository, "Owner/Name");
}

#[tokio::test]
async fn missing_and_uninstalled_repositories_give_the_same_error() {
    let client = reqwest::Client::new();
    // GitHub answers 404 on /installation for a repository the App cannot reach, missing or not.
    let missing = fake_github(StatusCode::NOT_FOUND, StatusCode::OK).await;
    // A repository the App can name but cannot read answers 422 on the token request.
    let uninstalled = fake_github_with_token(
        StatusCode::OK,
        StatusCode::UNPROCESSABLE_ENTITY,
        StatusCode::OK,
    )
    .await;
    let missing = lookup_linked_repository(&client, Some(missing), REPOSITORY, REPOSITORY_ID)
        .await
        .unwrap_err();
    let uninstalled =
        lookup_linked_repository(&client, Some(uninstalled), REPOSITORY, REPOSITORY_ID)
            .await
            .unwrap_err();
    assert!(matches!(missing, ApiError::RepositoryNotAvailable));
    assert!(matches!(uninstalled, ApiError::RepositoryNotAvailable));
    assert_eq!(status_of(missing), status_of(uninstalled));
}

#[tokio::test]
async fn a_repository_whose_id_changed_is_not_found() {
    let app = fake_github(StatusCode::OK, StatusCode::OK).await;
    let error = lookup_linked_repository(&reqwest::Client::new(), Some(app), REPOSITORY, 999)
        .await
        .unwrap_err();
    assert!(matches!(error, ApiError::RepositoryNotAvailable));
}

#[tokio::test]
async fn app_off_is_a_clear_error() {
    let error = lookup_linked_repository(&reqwest::Client::new(), None, REPOSITORY, REPOSITORY_ID)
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
    let error = lookup_linked_repository(
        &reqwest::Client::new(),
        Some(app),
        REPOSITORY,
        REPOSITORY_ID,
    )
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
    let error = lookup_linked_repository(
        &reqwest::Client::new(),
        Some(app),
        REPOSITORY,
        REPOSITORY_ID,
    )
    .await
    .unwrap_err();
    assert_eq!(status_of(error), StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn github_failure_answers_502_without_github_text() {
    let app = fake_github(StatusCode::INTERNAL_SERVER_ERROR, StatusCode::OK).await;
    let error = lookup_linked_repository(
        &reqwest::Client::new(),
        Some(app),
        REPOSITORY,
        REPOSITORY_ID,
    )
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
    let error = lookup_linked_repository(
        &reqwest::Client::new(),
        Some(app),
        REPOSITORY,
        REPOSITORY_ID,
    )
    .await
    .unwrap_err();
    assert_eq!(status_of(error), StatusCode::INTERNAL_SERVER_ERROR);
}

#[tokio::test]
async fn app_off_answers_503_and_says_so_in_the_body() {
    use axum::response::IntoResponse;
    let error = lookup_linked_repository(&reqwest::Client::new(), None, REPOSITORY, REPOSITORY_ID)
        .await
        .unwrap_err();
    let response = error.into_response();
    assert_eq!(response.status(), StatusCode::SERVICE_UNAVAILABLE);
    let bytes = axum::body::to_bytes(response.into_body(), usize::MAX)
        .await
        .expect("response body");
    let body: Value = serde_json::from_slice(&bytes).expect("json body");
    assert_eq!(body["error"], "GitHub App is off");
}

#[tokio::test(flavor = "multi_thread")]
async fn lookup_requires_a_signed_in_user() {
    let (_state, base) = fixture().await;
    let url =
        format!("{base}/systems/{SYSTEM_ID}/github-repository/lookup?repository={REPOSITORY}");
    let response = reqwest::Client::new().get(url).send().await.unwrap();
    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
}

/// Stores a System of another workspace with one private repository link of its own tenant.
fn link_in_other_workspace(state: &AppState) {
    let other = uuid::Uuid::parse_str(OTHER_SYSTEM_ID).unwrap();
    state
        .with_db(|db| {
            db.execute(
                "INSERT INTO systems (id, name, workspace_id, created_at) VALUES ($1, $2, $3, $4)",
                &[&other, &"Other tenant", &"workspace-other", &"original"],
            )?;
            db.execute(
                "INSERT INTO system_github_repositories VALUES ($1, $2, $3, $4)",
                &[&other, &"777", &"other/private", &"original"],
            )?;
            Ok(())
        })
        .expect("other tenant link");
}

#[tokio::test(flavor = "multi_thread")]
async fn a_repository_linked_only_by_another_workspace_is_not_found() {
    let (state, base) = fixture().await;
    link_in_other_workspace(&state);
    let url =
        format!("{base}/systems/{SYSTEM_ID}/github-repository/lookup?repository=other/private");
    let response = reqwest::Client::new()
        .get(url)
        .bearer_auth("allowed")
        .send()
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::NOT_FOUND);
}

#[tokio::test(flavor = "multi_thread")]
async fn the_tenant_gate_finds_only_links_of_the_callers_workspace() {
    let (state, _base) = fixture().await;
    link_in_other_workspace(&state);
    let other = load_workspace_link_by_name(&state, SYSTEM_ID, "other/private").expect("gate");
    assert!(other.is_none());
    let own = load_workspace_link_by_name(&state, OTHER_SYSTEM_ID, "other/private")
        .expect("gate")
        .expect("own workspace link");
    assert_eq!(own.repository_id, "777");
}
