use super::*;

const HEAD: &str = "7e39d83fc6a99f2c6a02cc7637c4de8db50da6ca";
const FIXTURE: &str = include_str!("routes.github_app_webhook_pull_request_fixture.json");

/// The fixture pull request event, with its action and head commit replaced.
fn pull_body(action: &str, sha: &str) -> Vec<u8> {
    let mut value: serde_json::Value = serde_json::from_str(FIXTURE).unwrap();
    value["action"] = action.into();
    value["pull_request"]["head"]["sha"] = sha.into();
    serde_json::to_vec(&value).unwrap()
}

#[test]
fn ping_is_answered_and_other_events_are_ignored() {
    assert_eq!(classify(Some("ping"), b"{}").unwrap(), Delivery::Ping);
    assert_eq!(classify(Some("push"), b"{}").unwrap(), Delivery::Ignore);
    assert_eq!(classify(None, b"{}").unwrap(), Delivery::Ignore);
}

#[test]
fn only_commit_actions_of_pull_requests_name_a_target() {
    for action in ["opened", "synchronize", "reopened", "ready_for_review"] {
        let delivery = classify(Some("pull_request"), &pull_body(action, HEAD)).unwrap();
        assert!(matches!(delivery, Delivery::Commit(_)), "{action}");
    }
    assert_eq!(
        classify(Some("pull_request"), &pull_body("closed", HEAD)).unwrap(),
        Delivery::Ignore
    );
}

#[test]
fn ignored_action_is_accepted_even_when_the_rest_of_the_body_does_not_match() {
    let body = br#"{"action":"closed","pull_request":"unexpected"}"#;
    assert_eq!(
        classify(Some("pull_request"), body).unwrap(),
        Delivery::Ignore
    );
    let unknown = br#"{"action":"frobnicated"}"#;
    assert_eq!(
        classify(Some("pull_request"), unknown).unwrap(),
        Delivery::Ignore
    );
}

#[test]
fn pull_request_target_comes_from_the_payload() {
    let target = PullTarget {
        repository_id: "537482687".to_string(),
        repository: "gagbo/ouro-closures".to_string(),
        pr_number: 5,
        head_sha: HEAD.to_string(),
    };
    assert_eq!(
        classify(Some("pull_request"), &pull_body("opened", HEAD)).unwrap(),
        Delivery::Commit(target)
    );
}

#[test]
fn head_sha_must_be_forty_lowercase_hex_characters() {
    assert!(classify(Some("pull_request"), &pull_body("opened", "abc123")).is_err());
    let upper = HEAD.to_uppercase();
    assert!(classify(Some("pull_request"), &pull_body("opened", &upper)).is_err());
}

#[test]
fn malformed_pull_request_body_is_an_error() {
    assert!(classify(Some("pull_request"), b"not json").is_err());
}

#[test]
fn fallback_reads_the_four_fields_of_a_commit_action() {
    let target = PullTarget {
        repository_id: "537482687".to_string(),
        repository: "gagbo/ouro-closures".to_string(),
        pr_number: 5,
        head_sha: HEAD.to_string(),
    };
    let fallback =
        super::super::github_app_webhook_fallback::fallback_target(&pull_body("opened", HEAD))
            .unwrap();
    assert_eq!(fallback, Delivery::Commit(target));
}
