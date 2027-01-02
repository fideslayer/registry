use super::system_delete_test_support::{fixture, SYSTEM_ID};
use super::system_github_repository_test_support::{bare, put};
use super::*;
use reqwest::{Method, StatusCode};
use serde_json::json;

const OTHER_SYSTEM_ID: &str = "00000000-0000-0000-0000-000000000002";

#[tokio::test(flavor = "multi_thread")]
async fn link_reads_replaces_and_removes_repository() {
    let (_state, base) = fixture().await;
    let url = format!("{base}/systems/{SYSTEM_ID}/github-repository");
    let first = json!({"repository_id": "123", "repository": "owner/name"});
    put(&url, "allowed", first, StatusCode::OK).await;
    let renamed = json!({"repository_id": "123", "repository": "owner/renamed"});
    put(&url, "allowed", renamed, StatusCode::OK).await;
    let read = reqwest::Client::new().get(&url).bearer_auth("allowed");
    let body: Value = read.send().await.unwrap().json().await.unwrap();
    assert_eq!(body["repository_id"], "123");
    assert_eq!(body["repository"], "owner/renamed");
    bare(Method::DELETE, &url, "allowed", StatusCode::NO_CONTENT).await;
    bare(Method::GET, &url, "allowed", StatusCode::NOT_FOUND).await;
    bare(Method::DELETE, &url, "allowed", StatusCode::NOT_FOUND).await;
}

#[tokio::test(flavor = "multi_thread")]
async fn two_systems_may_name_the_same_repository() {
    let (state, base) = fixture().await;
    let other = System {
        id: OTHER_SYSTEM_ID.into(),
        name: "Other".into(),
        workspace_id: "workspace-main".into(),
        pr_gate_approval: PrGateApproval::default(),
        approval_scope: ApprovalScope::default(),
        pr_gate_enforcement: true,
    };
    save_system_for_test(&state, &other).expect("second system");
    let body = json!({"repository_id": "456", "repository": "owner/shared"});
    let first = format!("{base}/systems/{SYSTEM_ID}/github-repository");
    put(&first, "allowed", body.clone(), StatusCode::OK).await;
    let second = format!("{base}/systems/{OTHER_SYSTEM_ID}/github-repository");
    put(&second, "allowed", body, StatusCode::OK).await;
}

#[tokio::test(flavor = "multi_thread")]
async fn link_requires_permission_and_valid_identity() {
    let (_state, base) = fixture().await;
    let url = format!("{base}/systems/{SYSTEM_ID}/github-repository");
    let valid = json!({"repository_id": "789", "repository": "owner/name"});
    put(&url, "denied", valid, StatusCode::FORBIDDEN).await;
    bare(Method::GET, &url, "denied", StatusCode::FORBIDDEN).await;
    bare(Method::DELETE, &url, "denied", StatusCode::FORBIDDEN).await;
    let leading_zero = json!({"repository_id": "0789", "repository": "owner/name"});
    put(&url, "allowed", leading_zero, StatusCode::BAD_REQUEST).await;
    let extra_segment = json!({"repository_id": "789", "repository": "owner/a/b"});
    put(&url, "allowed", extra_segment, StatusCode::BAD_REQUEST).await;
}

#[tokio::test(flavor = "multi_thread")]
async fn deleting_the_system_removes_its_link() {
    let (state, base) = fixture().await;
    let url = format!("{base}/systems/{SYSTEM_ID}/github-repository");
    let body = json!({"repository_id": "321", "repository": "owner/name"});
    put(&url, "allowed", body.clone(), StatusCode::OK).await;
    let system = format!("{base}/systems/{SYSTEM_ID}");
    bare(Method::DELETE, &system, "allowed", StatusCode::NO_CONTENT).await;
    let links = systems_service::system_github_repository::load_links(&state, SYSTEM_ID);
    assert!(links.expect("link query").is_empty());
    put(&url, "allowed", body, StatusCode::FORBIDDEN).await;
}

#[path = "link_tests/collection_tests.rs"]
mod collection_tests;
#[path = "../github_webhook/approval_tests.rs"]
mod github_webhook_approval_tests;
#[path = "../github_webhook/enforcement_link_tests.rs"]
mod github_webhook_enforcement_link_tests;
#[path = "../github_webhook/found_tests.rs"]
mod github_webhook_found_tests;
#[path = "../github_webhook/route_tests.rs"]
mod github_webhook_route_tests;
#[path = "../github_webhook/tests.rs"]
mod github_webhook_tests;
#[path = "link_tests/single_link_race_tests.rs"]
mod single_link_race_tests;
#[path = "link_tests/single_link_tests.rs"]
mod single_link_tests;
