use super::super::pr_validations_test_support::{fixture_with_web_app_url, link};
use super::super::*;
use crate::modules::api::service::github_app_webhook_delivery::PullTarget;
use crate::modules::api::service::github_app_webhook_target::check_body_for;

const SHA: &str = "0123456789abcdef0123456789abcdef01234567";

#[tokio::test(flavor = "multi_thread")]
async fn no_run_check_for_human_review_says_a_person_approves() {
    let web_app_url = Some("https://app.example.com/");
    let (state, base) = fixture_with_web_app_url(web_app_url, Some("webhook-test-secret")).await;
    let system = System {
        id: "00000000-0000-0000-0000-0000000000c1".into(),
        name: "Webhook human review".into(),
        workspace_id: "workspace-main".into(),
        pr_gate_approval: PrGateApproval::HumanReview,
        approval_scope: ApprovalScope::default(),
        pr_gate_enforcement: true,
    };
    save_system_for_test(&state, &system).expect("system");
    link(&base, &system.id, "880401", "owner/human").await;
    let target = PullTarget {
        repository_id: "880401".to_string(),
        repository: "owner/payload".to_string(),
        pr_number: 7,
        head_sha: SHA.to_string(),
    };
    let (_, _, body) = check_body_for(&state, &target)
        .unwrap()
        .expect("one System links the repository");
    assert_eq!(
        body["details_url"],
        "https://app.example.com/systems/00000000-0000-0000-0000-0000000000c1/runs"
    );
    assert!(body["output"]["summary"].as_str().unwrap().ends_with(
        "\nThis System needs a person to approve the run; the agent's own result is not enough."
    ));
    assert!(body["output"]["text"]
        .as_str()
        .unwrap()
        .contains("submit_run_result"));
}
