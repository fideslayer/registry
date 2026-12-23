use super::system_delete_assertions::*;
use super::system_delete_test_support::*;
use super::*;
use reqwest::{Method, StatusCode};

#[tokio::test(flavor = "multi_thread")]
async fn system_delete_retains_soft_deleted_report_audit() {
    verify_delete(false).await;
}

#[tokio::test(flavor = "multi_thread")]
async fn system_delete_retains_report_audit_with_environment_and_membership() {
    verify_delete(true).await;
}

async fn verify_delete(with_relations: bool) {
    let (state, base) = fixture().await;
    if with_relations {
        seed_relations(&state);
    }
    let report_id = create_report_fixture(&base).await;
    let report_url = format!("{base}/reports/{report_id}");
    assert!(request(Method::DELETE, &report_url, "allowed")
        .await
        .status()
        .is_success());
    let audit = report_audit(&state, &report_id);
    let system_url = format!("{base}/systems/{SYSTEM_ID}");
    assert_status(Method::DELETE, &system_url, "denied", StatusCode::FORBIDDEN).await;
    assert_status(Method::GET, &system_url, "allowed", StatusCode::OK).await;
    assert_eq!(report_audit(&state, &report_id), audit);
    assert_status(
        Method::DELETE,
        &system_url,
        "allowed",
        StatusCode::NO_CONTENT,
    )
    .await;
    assert_eq!(report_audit(&state, &report_id), audit);
    assert_status(Method::GET, &system_url, "allowed", StatusCode::FORBIDDEN).await;
    assert_status(
        Method::DELETE,
        &system_url,
        "allowed",
        StatusCode::FORBIDDEN,
    )
    .await;
    let systems: Value = request(Method::GET, &format!("{base}/systems"), "allowed")
        .await
        .json()
        .await
        .unwrap();
    assert_eq!(systems, serde_json::json!([]));
    assert_name_reusable(&state);
    assert_eq!(report_audit(&state, &report_id), audit);
}
