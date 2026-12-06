use super::super::not_applicable::tests::{record, set_switch, stored};
use crate::modules::api::service_tests::pr_validations_test_support::{
    fixture, link, OTHER_SYSTEM_ID, SHA, SYSTEM_ID,
};
use reqwest::StatusCode;

#[tokio::test]
async fn caller_without_edit_access_is_refused() {
    let (state, base) = fixture().await;
    link(&base, SYSTEM_ID, "123", "owner/name").await;
    set_switch(&base, true).await;

    let (status, _) = record(&base, SYSTEM_ID, "Bearer viewer", SHA, "no flow").await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    assert_eq!(stored(&state, SHA), Vec::<String>::new());
}


#[tokio::test]
async fn reason_and_commit_are_checked() {
    let (state, base) = fixture().await;
    link(&base, SYSTEM_ID, "123", "owner/name").await;
    set_switch(&base, true).await;
    let long = "x".repeat(501);
    for (sha, reason) in [(SHA, "   "), (SHA, long.as_str()), ("XYZ", "ok")] {
        let (status, _) = record(&base, SYSTEM_ID, "Bearer allowed", sha, reason).await;
        assert_eq!(status, StatusCode::BAD_REQUEST);
    }
    assert_eq!(stored(&state, SHA), Vec::<String>::new());
}


#[tokio::test]
async fn unlinked_system_is_refused() {
    let (_state, base) = fixture().await;
    set_switch(&base, true).await;

    let (status, _) = record(&base, OTHER_SYSTEM_ID, "Bearer allowed", SHA, "no flow").await;
    assert_eq!(status, StatusCode::CONFLICT);
}
