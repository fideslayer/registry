use super::super::pr_validations_test_support::{fixture_with_web_app_url, link, SYSTEM_ID};
use crate::modules::api::service::github_app_webhook_delivery::PullTarget;
use crate::modules::api::service::github_app_webhook_target::check_body_for;

const SHA: &str = "0123456789abcdef0123456789abcdef01234567";

#[tokio::test(flavor = "multi_thread")]
async fn enforcement_off_check_links_the_enforcement_page() {
    let (state, base) =
        fixture_with_web_app_url(Some("https://app.example.com"), Some("webhook-test-secret"))
            .await;
    link(&base, SYSTEM_ID, "880403", "owner/off").await;
    state
        .with_db(|db| {
            db.execute(
                "UPDATE systems SET pr_gate_enforcement = FALSE WHERE id::text = $1",
                &[&SYSTEM_ID],
            )?;
            Ok(())
        })
        .expect("enforcement off");
    let target = PullTarget {
        repository_id: "880403".to_string(),
        repository: "owner/payload".to_string(),
        pr_number: 7,
        head_sha: SHA.to_string(),
    };
    let (_, _, body) = check_body_for(&state, &target)
        .unwrap()
        .expect("the linked System gives a check");
    assert_eq!(body["conclusion"], "success");
    assert_eq!(
        body["details_url"],
        format!("https://app.example.com/systems/{SYSTEM_ID}/enforcement-off?repository=owner%2Foff&pr=7&sha={SHA}")
    );
}
