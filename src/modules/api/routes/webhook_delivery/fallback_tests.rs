use super::super::github_app_webhook_delivery::{classify, Delivery, PullTarget};
use octocrab::models::webhook_events::WebhookEvent;

const HEAD: &str = "7e39d83fc6a99f2c6a02cc7637c4de8db50da6ca";
const FIXTURE: &str = include_str!("../routes.github_app_webhook_pull_request_fixture.json");

/// The fixture pull request event, with its action and head commit replaced.
fn pull_body(action: &str, sha: &str) -> Vec<u8> {
    let mut value: serde_json::Value = serde_json::from_str(FIXTURE).unwrap();
    value["action"] = action.into();
    value["pull_request"]["head"]["sha"] = sha.into();
    serde_json::to_vec(&value).unwrap()
}

#[test]
fn fallback_reads_the_four_fields_of_a_commit_action() {
    let target = PullTarget {
        repository_id: "537482687".to_string(),
        repository: "gagbo/ouro-closures".to_string(),
        pr_number: 5,
        head_sha: HEAD.to_string(),
    };
    let fallback = super::super::github_app_webhook_fallback::fallback_target(
        serde_json::from_slice(&pull_body("opened", HEAD)).unwrap(),
    )
    .unwrap();
    assert_eq!(fallback, Delivery::Commit(target));
}

#[test]
fn typed_parse_failure_still_reads_the_commit_through_classify() {
    let mut value: serde_json::Value = serde_json::from_slice(&pull_body("opened", HEAD)).unwrap();
    value["pull_request"]
        .as_object_mut()
        .unwrap()
        .remove("base");
    let body = serde_json::to_vec(&value).unwrap();
    assert!(WebhookEvent::try_from_header_and_body("pull_request", &body).is_err());
    assert!(matches!(
        classify(Some("pull_request"), "delivery-1", &body).unwrap(),
        Delivery::Commit(_)
    ));
}
