use super::system_delete_test_support::SYSTEM_ID;
use super::*;
use reqwest::{Method, Response, StatusCode};

pub(super) async fn request(method: Method, url: &str, token: &str) -> Response {
    reqwest::Client::new()
        .request(method, url)
        .bearer_auth(token)
        .send()
        .await
        .unwrap()
}

pub(super) async fn assert_status(method: Method, url: &str, token: &str, expected: StatusCode) {
    let response = request(method, url, token).await;
    assert_eq!(
        response.status(),
        expected,
        "{}",
        response.text().await.unwrap()
    );
}

pub(super) fn assert_name_reusable(state: &AppState) {
    let environments = state
        .with_db(|db| load_environment_settings_for_test(db, "default"))
        .unwrap();
    assert!(environments
        .environments
        .iter()
        .all(|environment| environment.reference.scoped_system_id() != Some(SYSTEM_ID)));
    assert!(systems_repository::load_system_by_workspace_and_name(
        state,
        "workspace-main",
        "Disposable"
    )
    .unwrap()
    .is_none());
    assert!(
        systems_repository::load_systems_for_workspace(state, "workspace-main")
            .unwrap()
            .is_empty()
    );
    let replacement = System {
        id: uuid::Uuid::new_v4().to_string(),
        name: "Disposable".to_string(),
        workspace_id: "workspace-main".to_string(),
        pr_gate_approval: PrGateApproval::default(),
        approval_scope: ApprovalScope::default(),
        pr_gate_enforcement: true,
    };
    save_system_for_test(state, &replacement).expect("deleted name reusable with new identity");
    assert_eq!(
        systems_repository::load_system_by_workspace_and_name(
            state,
            "workspace-main",
            "Disposable"
        )
        .unwrap()
        .unwrap()
        .id,
        replacement.id
    );
    let duplicate = System {
        id: uuid::Uuid::new_v4().to_string(),
        ..replacement
    };
    assert!(
        save_system_for_test(state, &duplicate).is_err(),
        "active names remain unique"
    );
    assert!(systems_repository::update_system_name_and_gate(
        state, SYSTEM_ID, "Revived", None, None, None
    )
    .unwrap()
    .is_none());
    assert!(!crate::modules::api::service::systems_service::system_github_repository::delete_system_and_links(state, SYSTEM_ID).unwrap());
}
