use super::github_app_auth::{github_app_config_from, DEFAULT_API_URL};
use super::github_app_check_body::{check_run_body, check_state, PendingCheck};
use crate::modules::api::service::systems_service::pr_validations::Verdict;

#[test]
fn verdicts_map_to_check_status_and_conclusion() {
    assert_eq!(check_state(Verdict::Pending), ("in_progress", None));
    assert_eq!(
        check_state(Verdict::Approved),
        ("completed", Some("success"))
    );
    assert_eq!(check_state(Verdict::Failed), ("completed", Some("failure")));
    assert_eq!(
        check_state(Verdict::Rejected),
        ("completed", Some("failure"))
    );
}

#[test]
fn check_run_body_names_the_action_job_and_commit() {
    let sha = "0123456789abcdef0123456789abcdef01234567";
    let check = PendingCheck {
        repository: "owner/name".to_string(),
        head_sha: sha.to_string(),
        run_id: "run-1".to_string(),
        verdict: Verdict::Rejected,
    };
    let body = check_run_body(&check);
    assert_eq!(body["name"], "validation");
    assert_eq!(body["head_sha"], sha);
    assert_eq!(body["status"], "completed");
    assert_eq!(body["conclusion"], "failure");
    assert_eq!(body["external_id"], "run-1");
    assert_eq!(body["output"]["title"], "FidesLayer: rejected");

    let pending = PendingCheck {
        verdict: Verdict::Pending,
        ..check
    };
    let body = check_run_body(&pending);
    assert_eq!(body["status"], "in_progress");
    assert!(body.get("conclusion").is_none());
}

#[test]
fn missing_app_id_or_key_turns_the_feature_off() {
    let key = Some("-----BEGIN PRIVATE KEY-----".to_string());
    assert!(github_app_config_from(None, key.clone(), None).is_none());
    assert!(github_app_config_from(Some(" ".to_string()), key, None).is_none());
    assert!(github_app_config_from(Some("1".to_string()), None, None).is_none());
    assert!(github_app_config_from(Some("1".to_string()), Some(String::new()), None).is_none());
}

#[test]
fn configured_app_defaults_to_public_api_url() {
    let config = github_app_config_from(Some("5983182".to_string()), Some("key".to_string()), None)
        .expect("configured");
    assert_eq!(config.app_id, "5983182");
    assert_eq!(config.api_url, DEFAULT_API_URL);
    let custom = github_app_config_from(
        Some("1".to_string()),
        Some("key".to_string()),
        Some("https://ghe.example.com/api/v3/".to_string()),
    )
    .expect("configured");
    assert_eq!(custom.api_url, "https://ghe.example.com/api/v3");
}
