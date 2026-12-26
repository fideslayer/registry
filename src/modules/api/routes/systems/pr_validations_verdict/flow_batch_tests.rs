//! A verdict skips the Runs whose Flow belongs to another System.
use axum::http::{header::AUTHORIZATION, HeaderMap};

use crate::modules::api::service::{
    systems_service::pr_validations::{
        service::{lookup_commit, Lookup},
        PrValidationQuery,
    },
    AppState,
};
use crate::modules::api::service_tests::pr_validations_seed::{seed_flow, seed_run, RunSeed};
use crate::modules::api::service_tests::pr_validations_test_support::{
    fixture, link, SHA, SYSTEM_ID,
};

/// Seeds a passing Run of pull request 7 in repository 123 for one Flow.
fn passing_run(state: &AppState, id: &str, flow_id: &str, created_at: &str) {
    let run = RunSeed {
        id,
        flow_id,
        repository_id: "123",
        created_at,
        status: "done",
        review: Some("pass"),
    };
    seed_run(state, &run);
}

/// Reads the Run that decides the verdict of the commit in repository 123.
async fn decided_by(state: &AppState) -> String {
    let mut headers = HeaderMap::new();
    headers.insert(AUTHORIZATION, "Bearer allowed".parse().unwrap());
    let query = PrValidationQuery {
        sha: Some(SHA.to_string()),
        repository_id: Some("123".to_string()),
    };
    match lookup_commit(state, &headers, SYSTEM_ID, &query, None).await {
        Ok(Lookup::Found(validation)) => validation.run_id,
        Ok(_) => "other".to_string(),
        Err(error) => error.to_string(),
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn runs_of_another_systems_flow_do_not_decide() {
    let (state, base) = fixture().await;
    link(&base, SYSTEM_ID, "123", "owner/api").await;
    seed_flow(&state, "flow-a", SYSTEM_ID);
    seed_flow(&state, "flow-b", SYSTEM_ID);
    seed_flow(&state, "flow-elsewhere", "system-elsewhere");
    passing_run(&state, "run-a", "flow-a", "2026-11-01T00:00:00Z");
    passing_run(&state, "run-b", "flow-b", "2026-11-02T00:00:00Z");
    passing_run(
        &state,
        "run-elsewhere",
        "flow-elsewhere",
        "2026-11-04T00:00:00Z",
    );
    assert_eq!(decided_by(&state).await, "run-b");
}
