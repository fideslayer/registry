use super::super::pr_validations_test_support::{fixture, get, link, SHA, SYSTEM_ID};
use crate::modules::api::service::github_app_check_body::enforcement_off_check_body;

/// Sets the enforcement column in SQL, the way a System manager's update does.
fn set_enforcement(state: &crate::modules::api::service::AppState, on: bool) {
    state
        .with_db(|db| {
            db.execute(
                "UPDATE systems SET pr_gate_enforcement = $1 WHERE id::text = $2",
                &[&on, &SYSTEM_ID],
            )?;
            Ok(())
        })
        .expect("enforcement saved");
}

#[tokio::test(flavor = "multi_thread")]
async fn enforcement_off_approves_without_a_run_and_on_restores_the_gate() {
    let (state, base) = fixture().await;
    link(&base, SYSTEM_ID, "123", "owner/name").await;

    set_enforcement(&state, false);
    let (status, body) = get(&base, SYSTEM_ID, "gha-main", &format!("?sha={SHA}")).await;
    assert_eq!(status.as_u16(), 200);
    assert_eq!(body["status"], "approved");
    assert_eq!(body["enforcement"], "off");
    assert_eq!(body["repository"], "owner/name");
    assert_eq!(body["title"], "FidesLayer: enforcement off");
    assert!(body["run_id"].is_null());

    set_enforcement(&state, true);
    let (status, body) = get(&base, SYSTEM_ID, "gha-main", &format!("?sha={SHA}")).await;
    assert_eq!(status.as_u16(), 404);
    assert_eq!(body["reason"], "no_run");
}

#[test]
fn enforcement_off_check_is_a_success_that_names_the_reason_and_has_no_run() {
    let body = enforcement_off_check_body(SHA, None);
    assert_eq!(body["conclusion"], "success");
    assert_eq!(body["output"]["title"], "FidesLayer: enforcement off");
    assert!(body.get("external_id").is_none());
    assert!(body.get("details_url").is_none());
}
