//! A 422 answer and a missing installation keep the no-run answer, so a user caller reads no verdict.
use super::super::pr_validations_test_support::{fixture, link, SYSTEM_ID};
use super::verdict_github_failure_tests::read;
use crate::modules::api::service::systems_service::pr_validations::service::Lookup;
use axum::http::StatusCode;

#[tokio::test(flavor = "multi_thread")]
async fn a_422_answer_and_a_missing_installation_stay_no_run() {
    let (state, base) = fixture().await;
    link(&base, SYSTEM_ID, "123", "owner/name").await;
    link(&base, SYSTEM_ID, "456", "owner/not-installed").await;
    // GET /installation answers 404 for owner/not-installed, so that link never reaches the token call.
    let unknown = read(&state, StatusCode::OK, StatusCode::UNPROCESSABLE_ENTITY).await;
    assert!(matches!(unknown, Ok(Lookup::NoRun)));
    let missing = read(
        &state,
        StatusCode::NOT_FOUND,
        StatusCode::INTERNAL_SERVER_ERROR,
    )
    .await;
    assert!(matches!(missing, Ok(Lookup::NoRun)));
}
