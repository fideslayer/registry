use axum::http::StatusCode;
use serde_json::{json, Value};

use super::github_mock::{github_app, github_app_failing};
use crate::modules::api::service::{
    systems_repository::load_system,
    systems_service::{
        pr_republish::{
            gate_changed, link_needs_republish,
            pulls::{open_pull_targets, republish, MAX_PULLS},
        },
        system_github_repository::SystemGithubRepository,
    },
};
use crate::modules::api::service_tests::pr_validations_test_support::{fixture, link, SYSTEM_ID};

#[path = "../pr_validations_verdict/above_limit/support.rs"]
mod above_limit_support;
#[path = "../pr_validations_verdict/above_limit/tests.rs"]
mod above_limit_tests;
#[path = "link_publish_tests.rs"]
mod link_publish_tests;
#[path = "publish_tests.rs"]
mod publish_tests;
// The verdict tests for repository gates live beside the verdict code; this module runs them too.
#[path = "../pr_validations_verdict/repository_gate_tests.rs"]
mod repository_gate_tests;
#[path = "../pr_validations_verdict/several_repositories_tests.rs"]
mod several_repositories_tests;

const SHA: &str = "0123456789abcdef0123456789abcdef01234567";

fn linked(repository: &str) -> SystemGithubRepository {
    SystemGithubRepository {
        system_id: SYSTEM_ID.to_string(),
        repository_id: "42".to_string(),
        repository: repository.to_string(),
        pr_gate_enforcement: None,
        approval_scope: None,
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn enforcement_change_counts_and_same_values_do_not() {
    let (state, _base) = fixture().await;
    let before = load_system(&state, SYSTEM_ID)
        .expect("load")
        .expect("system");
    let mut after = before.clone();
    assert!(!gate_changed(&before, &after));
    after.pr_gate_enforcement = !before.pr_gate_enforcement;
    assert!(gate_changed(&before, &after));
}

#[tokio::test(flavor = "multi_thread")]
async fn a_link_change_counts_only_when_the_repository_gets_other_values() {
    let (state, _base) = fixture().await;
    let system = load_system(&state, SYSTEM_ID)
        .expect("load")
        .expect("system");
    let before = linked("owner/name");
    let mut after = linked("owner/renamed");
    after.pr_gate_enforcement = Some(system.pr_gate_enforcement);
    after.approval_scope = Some(system.approval_scope);
    assert!(!link_needs_republish(&system, Some(&before), &after));
    after.pr_gate_enforcement = Some(!system.pr_gate_enforcement);
    assert!(link_needs_republish(&system, Some(&before), &after));
}

#[tokio::test(flavor = "multi_thread")]
async fn a_new_link_always_needs_a_republish() {
    let (state, _base) = fixture().await;
    let system = load_system(&state, SYSTEM_ID)
        .expect("load")
        .expect("system");
    let after = linked("owner/name");
    assert!(link_needs_republish(&system, None, &after));
}

#[test]
fn open_pulls_map_to_targets_and_skip_entries_without_a_head() {
    let pulls = json!([{"number": 9}, {"number": 8, "head": {"sha": SHA}}]);
    let targets = open_pull_targets(&linked("owner/name"), &pulls);
    assert_eq!(targets.len(), 1);
    assert_eq!(targets[0].pr_number, 8);
    assert_eq!(targets[0].head_sha, SHA);
    assert_eq!(targets[0].repository, "owner/name");
}

#[test]
fn open_pulls_stop_at_the_cap() {
    let entries = (1..=MAX_PULLS + 50)
        .map(|number| json!({"number": number, "head": {"sha": SHA}}))
        .collect();
    let pulls = Value::Array(entries);
    assert_eq!(
        open_pull_targets(&linked("owner/name"), &pulls).len(),
        MAX_PULLS
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn republish_without_a_link_makes_no_github_call() {
    let (state, _base) = fixture().await;
    // The failing fake would return an error if the republish called GitHub.
    let app = github_app_failing(StatusCode::OK, StatusCode::INTERNAL_SERVER_ERROR).await;
    assert!(republish(&state, SYSTEM_ID, app).await.is_ok());
}

#[tokio::test(flavor = "multi_thread")]
async fn republish_reads_open_pulls_and_reports_a_github_error() {
    let (state, base) = fixture().await;
    link(&base, SYSTEM_ID, "123", "owner/name").await;
    let app = github_app(Some(SHA)).await;
    assert!(republish(&state, SYSTEM_ID, app).await.is_ok());
    let failing = github_app_failing(StatusCode::OK, StatusCode::INTERNAL_SERVER_ERROR).await;
    assert!(republish(&state, SYSTEM_ID, failing).await.is_err());
}
