//! Verdicts above the search limit that Runs and records decide, in a System that links 21 GitHub repositories.
//! A repository hint in the request picks one of those links when it matches exactly one.
use std::sync::Arc;

use axum::{
    http::{header::AUTHORIZATION, HeaderMap, StatusCode},
    response::IntoResponse,
};

use super::super::github_mock::github_app_seen;
use super::above_limit_support::{
    many_repositories, passing_run, record, soft_delete, switch_on, verdict,
};
use crate::modules::api::service::{
    systems_service::pr_validations::{
        service::{lookup_commit, Lookup},
        PrValidationQuery, RepositoryHint,
    },
    AppState,
};
use crate::modules::api::service_tests::pr_validations_test_support::{SHA, SYSTEM_ID};

/// Runs one statement on the database.
fn sql(state: &AppState, statement: &str) {
    state
        .with_db(|db| Ok(db.batch_execute(statement)?))
        .expect("statement");
}

/// Links 21 repositories. Repository 9001 has a passing Run of an earlier commit, which
/// an approval still carries over from.
async fn with_earlier_run() -> Arc<AppState> {
    let state = many_repositories().await;
    sql(
        &state,
        "UPDATE system_github_repositories SET \
         dismiss_stale_approvals = FALSE WHERE github_repository_id = '9001'",
    );
    passing_run(&state, "run-earlier", "9001", SYSTEM_ID);
    sql(
        &state,
        &format!(
            "UPDATE runs SET github_head_sha = '{}' WHERE id = 'run-earlier'",
            "1".repeat(40)
        ),
    );
    state
}

/// Reads the verdict of the commit for a user, with a repository id, a hint or neither.
/// A fake GitHub has an open pull request with this commit as head.
async fn read_as(state: &AppState, repository_id: Option<&str>, hint: Option<&str>) -> String {
    let mut headers = HeaderMap::new();
    headers.insert(AUTHORIZATION, "Bearer allowed".parse().unwrap());
    let query = PrValidationQuery {
        sha: Some(SHA.to_string()),
        repository_id: repository_id.map(str::to_string),
    };
    let repository_hint = RepositoryHint {
        repository_hint: hint.map(str::to_string),
    };
    let app = github_app_seen(Some(SHA)).await.0;
    match lookup_commit(
        state,
        &headers,
        SYSTEM_ID,
        (&query, &repository_hint),
        Some(app),
    )
    .await
    {
        Ok(Lookup::Found(validation)) => validation.run_id,
        Ok(Lookup::NoRun) => "no_run".to_string(),
        Ok(_) => "other".to_string(),
        Err(error) => error.to_string(),
    }
}

/// Reads the verdict of the commit for a user with a repository hint, and gives the status and
/// body text of the error that the read returns.
async fn read_error_as(state: &AppState, hint: &str) -> (StatusCode, String) {
    let mut headers = HeaderMap::new();
    headers.insert(AUTHORIZATION, "Bearer allowed".parse().unwrap());
    let query = PrValidationQuery {
        sha: Some(SHA.to_string()),
        repository_id: None,
    };
    let repository_hint = RepositoryHint {
        repository_hint: Some(hint.to_string()),
    };
    let app = github_app_seen(Some(SHA)).await.0;
    let error = lookup_commit(
        state,
        &headers,
        SYSTEM_ID,
        (&query, &repository_hint),
        Some(app),
    )
    .await
    .err()
    .expect("an error");
    let response = error.into_response();
    let status = response.status();
    let bytes = axum::body::to_bytes(response.into_body(), usize::MAX)
        .await
        .expect("body");
    (status, String::from_utf8(bytes.to_vec()).expect("utf8"))
}

#[tokio::test(flavor = "multi_thread")]
async fn a_repository_hint_picks_its_run_and_no_hint_is_refused() {
    let state = with_earlier_run().await;
    assert_eq!(
        read_as(&state, None, Some("owner/repository-1")).await,
        "run-earlier"
    );
    assert!(read_as(&state, None, None)
        .await
        .contains("too many GitHub repositories"));
}

/// Stored data that does not decode gives a 500 whose body never shows the stored text.
#[tokio::test(flavor = "multi_thread")]
async fn damaged_stored_run_answers_500_without_its_data() {
    let state = with_earlier_run().await;
    sql(
        &state,
        "UPDATE runs SET data = '{\"damaged\":\"stored-secret\"}' WHERE id = 'run-earlier'",
    );
    let (status, body) = read_error_as(&state, "owner/repository-1").await;
    assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR);
    assert!(!body.contains("stored-secret"));
}

#[tokio::test(flavor = "multi_thread")]
async fn a_repository_hint_ignores_ascii_case() {
    let state = with_earlier_run().await;
    assert_eq!(
        read_as(&state, None, Some("OWNER/Repository-1")).await,
        "run-earlier"
    );
}

/// A hint that no linked repository has is ignored, so the answer is the one without a hint.
#[tokio::test(flavor = "multi_thread")]
async fn an_unlinked_hint_is_ignored() {
    let state = with_earlier_run().await;
    assert_eq!(
        read_as(&state, None, Some("other/thing")).await,
        read_as(&state, None, None).await
    );
}

/// A hint that is not `owner/name` matches no link, so it is ignored.
#[tokio::test(flavor = "multi_thread")]
async fn a_malformed_hint_is_ignored() {
    let state = with_earlier_run().await;
    assert_eq!(
        read_as(&state, None, Some("not-a-full-name")).await,
        read_as(&state, None, None).await
    );
}

/// An empty hint counts as no hint.
#[tokio::test(flavor = "multi_thread")]
async fn an_empty_hint_counts_as_no_hint() {
    let state = with_earlier_run().await;
    assert_eq!(
        read_as(&state, None, Some("")).await,
        read_as(&state, None, None).await
    );
}

/// Two links that carry one name match no single link, so the hint is ignored.
#[tokio::test(flavor = "multi_thread")]
async fn a_hint_that_two_links_carry_is_ignored() {
    let state = with_earlier_run().await;
    sql(
        &state,
        "UPDATE system_github_repositories SET repository = 'owner/repository-1' \
         WHERE github_repository_id = '9002'",
    );
    assert_eq!(
        read_as(&state, None, Some("owner/repository-1")).await,
        read_as(&state, None, None).await
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn a_repository_id_wins_over_a_hint() {
    let state = with_earlier_run().await;
    assert_ne!(
        read_as(&state, Some("9002"), Some("owner/repository-1")).await,
        "run-earlier"
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn one_run_in_a_gate_on_repository_gives_its_verdict() {
    let state = many_repositories().await;
    passing_run(&state, "run-one", "9001", SYSTEM_ID);
    assert_eq!(verdict(&state).await, "run-one");
}

#[tokio::test(flavor = "multi_thread")]
async fn one_run_in_a_gate_off_repository_answers_enforcement_off() {
    let state = many_repositories().await;
    passing_run(&state, "run-off", "9005", SYSTEM_ID);
    assert_eq!(verdict(&state).await, "off");
}

#[tokio::test(flavor = "multi_thread")]
async fn runs_in_two_repositories_still_need_the_repository_id() {
    let state = many_repositories().await;
    passing_run(&state, "run-api", "9001", SYSTEM_ID);
    passing_run(&state, "run-web", "9002", SYSTEM_ID);
    assert!(verdict(&state)
        .await
        .contains("more than one linked repository"));
}

#[tokio::test(flavor = "multi_thread")]
async fn a_run_and_a_record_in_two_repositories_need_the_repository_id() {
    let state = many_repositories().await;
    passing_run(&state, "run-api", "9001", SYSTEM_ID);
    switch_on(&state);
    record(&state, "9002");
    assert!(verdict(&state)
        .await
        .contains("more than one linked repository"));
}

#[tokio::test(flavor = "multi_thread")]
async fn a_record_alone_still_needs_the_repository_id() {
    let state = many_repositories().await;
    switch_on(&state);
    record(&state, "9003");
    assert!(verdict(&state).await.contains("repository_id is required"));
}

#[tokio::test(flavor = "multi_thread")]
async fn a_run_and_a_record_in_one_repository_give_the_run_verdict() {
    let state = many_repositories().await;
    passing_run(&state, "run-both", "9001", SYSTEM_ID);
    switch_on(&state);
    record(&state, "9001");
    assert_eq!(verdict(&state).await, "run-both");
}

#[tokio::test(flavor = "multi_thread")]
async fn a_record_that_the_switch_turned_off_does_not_count() {
    let state = many_repositories().await;
    passing_run(&state, "run-a", "9001", SYSTEM_ID);
    record(&state, "9002");
    assert_eq!(verdict(&state).await, "run-a");
}

#[tokio::test(flavor = "multi_thread")]
async fn a_deleted_run_and_a_run_of_another_system_do_not_decide() {
    let state = many_repositories().await;
    passing_run(&state, "run-own", "9002", SYSTEM_ID);
    passing_run(&state, "run-gone", "9001", SYSTEM_ID);
    soft_delete(&state, "run-gone");
    passing_run(&state, "run-foreign", "9003", "system-other");
    assert_eq!(verdict(&state).await, "run-own");
}
