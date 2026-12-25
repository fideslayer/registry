use super::super::pr_validations_seed::seed_flow;
use super::super::pr_validations_test_support::{
    fixture, fixture_with_web_app_url, link, SYSTEM_ID,
};
use crate::modules::api::service::github_app_webhook_delivery::PullTarget;
use crate::modules::api::service::github_app_webhook_target::check_body_for;
use crate::modules::api::service::systems_repository::set_dismiss_stale_approvals;
use crate::modules::api::service::AppState;

const SHA: &str = "0123456789abcdef0123456789abcdef01234567";
const NEW_SHA: &str = "fedcba9876543210fedcba9876543210fedcba98";

/// Seeds a done Run with a passing verdict on one commit of the linked repository.
fn seed_passing_run(state: &AppState) {
    seed_flow(state, "flow-found", SYSTEM_ID);
    state
        .with_db(|db| {
            let data = r#"{"id": "run-found", "flow_id": "flow-found", "status": "done", "review_decision": "pass", "created_at": "2026-11-01T00:00:00Z"}"#;
            db.execute(
                "INSERT INTO runs (id, flow_id, data, created_at, github_repository_id, github_repository, github_pr_number, github_head_sha) VALUES ('run-found', 'flow-found', $1, '2026-11-01T00:00:00Z', '880401', 'owner/found', 7, $2)",
                &[&data, &SHA],
            )?;
            Ok(())
        })
        .expect("run");
}

#[tokio::test(flavor = "multi_thread")]
async fn passing_run_on_the_commit_gets_the_success_check() {
    let (state, base) =
        fixture_with_web_app_url(Some("https://app.example.com"), Some("webhook-test-secret"))
            .await;
    link(&base, SYSTEM_ID, "880401", "owner/found").await;
    seed_passing_run(&state);
    let target = PullTarget {
        repository_id: "880401".to_string(),
        repository: "owner/payload".to_string(),
        pr_number: 7,
        head_sha: SHA.to_string(),
    };
    let (repository, repository_id, body) = check_body_for(&state, &target)
        .unwrap()
        .expect("the Run gives a check");
    assert_eq!(repository, "owner/found");
    assert_eq!(repository_id, 880_401);
    assert_eq!(body["name"], "validation");
    assert_eq!(body["conclusion"], "success");
    assert_eq!(body["head_sha"], SHA);
    assert_eq!(body["status"], "completed");
    assert_eq!(
        body["details_url"],
        "https://app.example.com/systems/00000000-0000-0000-0000-0000000000a1/runs/run-found/verdict?repository=owner/found&pr=7&sha=0123456789abcdef0123456789abcdef01234567"
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn approval_of_an_earlier_commit_covers_the_pushed_head_and_links_the_tested_commit() {
    let (state, base) =
        fixture_with_web_app_url(Some("https://app.example.com"), Some("webhook-test-secret"))
            .await;
    link(&base, SYSTEM_ID, "880401", "owner/found").await;
    set_dismiss_stale_approvals(&state, SYSTEM_ID, false).expect("setting");
    seed_passing_run(&state);
    let target = PullTarget {
        repository_id: "880401".to_string(),
        repository: "owner/payload".to_string(),
        pr_number: 7,
        head_sha: NEW_SHA.to_string(),
    };
    let (_, _, body) = check_body_for(&state, &target)
        .unwrap()
        .expect("the carried-over approval gives a check");
    assert_eq!(body["conclusion"], "success");
    assert_eq!(body["head_sha"], NEW_SHA);
    assert_eq!(
        body["details_url"],
        format!("https://app.example.com/systems/00000000-0000-0000-0000-0000000000a1/runs/run-found/verdict?repository=owner/found&pr=7&sha={SHA}")
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn link_with_a_non_numeric_repository_id_posts_nothing() {
    let (state, base) = fixture().await;
    link(&base, SYSTEM_ID, "880402", "owner/odd").await;
    // The link endpoint refuses a non-numeric id, so the row is written directly.
    state
        .with_db(|db| {
            db.execute(
                &format!("UPDATE system_github_repositories SET github_repository_id = 'not-a-number' WHERE system_id = '{SYSTEM_ID}'"),
                &[],
            )?;
            Ok(())
        })
        .expect("row");
    let target = PullTarget {
        repository_id: "not-a-number".to_string(),
        repository: "owner/payload".to_string(),
        pr_number: 7,
        head_sha: SHA.to_string(),
    };
    assert!(check_body_for(&state, &target).unwrap().is_none());
}
