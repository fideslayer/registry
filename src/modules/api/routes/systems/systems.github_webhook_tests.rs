use super::super::pr_validations_test_support::{fixture, fixture_with_web_app_url, link};
use super::super::system_github_repository_test_support::bare;
use super::super::*;
use crate::modules::api::service::github_app_webhook_delivery::PullTarget;
use crate::modules::api::service::github_app_webhook_target::check_body_for;
use crate::modules::api::service::systems_service::system_github_repository::load_links_by_repository_id;
use reqwest::{Method, StatusCode};

const SHA: &str = "0123456789abcdef0123456789abcdef01234567";

/// Saves one more System in this test's database and returns its id.
fn extra_system(state: &AppState, id: &str) -> String {
    let system = System {
        id: id.into(),
        name: format!("Webhook {id}"),
        workspace_id: "workspace-main".into(),
        pr_gate_approval: PrGateApproval::default(),
        approval_scope: ApprovalScope::default(),
        pr_gate_enforcement: true,
    };
    save_system_for_test(state, &system).expect("system");
    id.to_string()
}

#[tokio::test(flavor = "multi_thread")]
async fn only_active_links_to_the_repository_are_counted() {
    let (state, base) = fixture().await;
    let first = extra_system(&state, "00000000-0000-0000-0000-0000000000b1");
    let second = extra_system(&state, "00000000-0000-0000-0000-0000000000b2");
    link(&base, &first, "880101", "owner/one").await;
    link(&base, &second, "880101", "owner/one").await;
    assert_eq!(
        load_links_by_repository_id(&state, "880101").unwrap().len(),
        2
    );
    let url = format!("{base}/systems/{second}");
    bare(Method::DELETE, &url, "allowed", StatusCode::NO_CONTENT).await;
    assert_eq!(
        load_links_by_repository_id(&state, "880101").unwrap().len(),
        1
    );
    assert!(load_links_by_repository_id(&state, "880102")
        .unwrap()
        .is_empty());
}

#[tokio::test(flavor = "multi_thread")]
async fn commit_without_a_run_gets_the_no_run_check_for_the_linked_repository() {
    let web_app_url = Some("https://app.example.com/");
    let (state, base) = fixture_with_web_app_url(web_app_url, Some("webhook-test-secret")).await;
    let system = extra_system(&state, "00000000-0000-0000-0000-0000000000b3");
    link(&base, &system, "880201", "owner/linked").await;
    let target = PullTarget {
        repository_id: "880201".to_string(),
        repository: "owner/payload".to_string(),
        pr_number: 7,
        head_sha: SHA.to_string(),
    };
    let (repository, repository_id, body) = check_body_for(&state, &target)
        .unwrap()
        .expect("one System links the repository");
    assert_eq!(repository, "owner/linked");
    assert_eq!(repository_id, 880_201);
    assert_eq!(body["name"], "validation");
    assert_eq!(body["output"]["title"], "FidesLayer: no run");
    assert_eq!(
        body["details_url"],
        "https://app.example.com/systems/00000000-0000-0000-0000-0000000000b3/runs"
    );
    assert_eq!(
        body["output"]["summary"],
        format!("No FidesLayer run checked this commit yet (owner/linked@{SHA}). An AI agent must run the matching FidesLayer flows on this pull request.\nThis System lets the agent's own run approve this pull request; no person needs to approve.")
    );
    assert!(body["output"]["text"]
        .as_str()
        .unwrap()
        .contains("submit_run_result"));
}

#[tokio::test(flavor = "multi_thread")]
async fn zero_or_two_systems_post_nothing() {
    let (state, base) = fixture().await;
    let target = |id: &str| PullTarget {
        repository_id: id.to_string(),
        repository: "owner/payload".to_string(),
        pr_number: 7,
        head_sha: SHA.to_string(),
    };
    assert!(check_body_for(&state, &target("880301")).unwrap().is_none());
    let first = extra_system(&state, "00000000-0000-0000-0000-0000000000b4");
    let second = extra_system(&state, "00000000-0000-0000-0000-0000000000b5");
    link(&base, &first, "880302", "owner/shared").await;
    link(&base, &second, "880302", "owner/shared").await;
    assert!(check_body_for(&state, &target("880302")).unwrap().is_none());
}
