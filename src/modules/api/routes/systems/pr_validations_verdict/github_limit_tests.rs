//! Limits the GitHub requests of one verdict lookup in a System that links many repositories.
use super::super::github_mock::github_app_seen;
use crate::modules::api::service::{
    systems_service::pr_validations::{
        service::{lookup_commit, Lookup},
        PrValidationQuery,
    },
    ApiError, AppState,
};
use crate::modules::api::service_tests::pr_validations_test_support::{fixture, SHA, SYSTEM_ID};
use axum::http::{header::AUTHORIZATION, HeaderMap};

/// Links this many repositories, with the ids 9001, 9002 and so on.
fn link_repositories(state: &AppState, count: usize) {
    let link = format!("INSERT INTO system_github_repositories (system_id, github_repository_id, repository, created_at) SELECT '{SYSTEM_ID}', (9000 + n)::text, 'owner/repository-' || n, 'now' FROM generate_series(1, {count}) AS n");
    state
        .with_db(|db| Ok(db.batch_execute(&link)?))
        .expect("links");
}

/// Reads the verdict of a commit that no repository has. Gives the answer and the number of GitHub requests.
async fn read(state: &AppState, repository_id: Option<&str>) -> (String, usize) {
    let mut headers = HeaderMap::new();
    headers.insert(AUTHORIZATION, "Bearer allowed".parse().unwrap());
    let query = PrValidationQuery {
        sha: Some(SHA.to_string()),
        repository_id: repository_id.map(str::to_string),
    };
    let (app, seen) = github_app_seen(Some("another-head")).await;
    let answer = match lookup_commit(state, &headers, SYSTEM_ID, &query, Some(app)).await {
        Ok(Lookup::NoRun) => "no_run".to_string(),
        Ok(_) => "other".to_string(),
        Err(ApiError::BadRequest(message)) => message,
        Err(error) => error.to_string(),
    };
    let requests = seen.lock().unwrap().len();
    (answer, requests)
}

#[tokio::test(flavor = "multi_thread")]
async fn five_repositories_are_searched() {
    let (state, _base) = fixture().await;
    link_repositories(&state, 5);
    assert_eq!(read(&state, None).await, ("no_run".to_string(), 15));
}

#[tokio::test(flavor = "multi_thread")]
async fn a_system_with_many_repositories_needs_the_repository_id_and_asks_github_nothing() {
    let (state, _base) = fixture().await;
    link_repositories(&state, 22);
    let (answer, requests) = read(&state, None).await;
    assert!(answer.contains("repository_id is required"), "{answer}");
    assert_eq!(requests, 0);
    assert_eq!(read(&state, Some("9022")).await, ("no_run".to_string(), 3));
}
