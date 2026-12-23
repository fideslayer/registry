use crate::modules::api::service_tests::pr_validations_test_support::fixture;
use reqwest::{header::AUTHORIZATION, StatusCode};
use serde_json::{json, Value};

const PATH: &str = "/workspaces/workspace-main/settings/not-applicable";

/// Reads the switch as the given authorization header value.
async fn read(base: &str, auth: &str) -> Value {
    let url = format!("{base}{PATH}");
    let response = reqwest::Client::new().get(url).header(AUTHORIZATION, auth).send().await;
    response.unwrap().json::<Value>().await.unwrap_or(Value::Null)
}

/// Writes the switch with the given authorization header, or none when `auth` is None.
async fn write(base: &str, auth: Option<&str>, on: bool) -> StatusCode {
    let client = reqwest::Client::new();
    let body = json!({ "allow_not_applicable_validation": on });
    let request = client.put(format!("{base}{PATH}")).json(&body);
    let request = match auth {
        Some(auth) => request.header(AUTHORIZATION, auth),
        None => request,
    };
    request.send().await.unwrap().status()
}

#[tokio::test]
async fn owner_turns_the_switch_on_and_off() {
    let (_state, base) = fixture().await;
    assert_eq!(write(&base, Some("Bearer owner-token"), true).await, StatusCode::OK);
    assert_eq!(read(&base, "Bearer allowed").await["allow_not_applicable_validation"], true);
    assert_eq!(write(&base, Some("Bearer owner-token"), false).await, StatusCode::OK);
    assert_eq!(read(&base, "Bearer allowed").await["allow_not_applicable_validation"], false);
}

#[tokio::test]
async fn member_cannot_change_the_switch() {
    let (_state, base) = fixture().await;
    assert_eq!(write(&base, Some("Bearer owner-token"), false).await, StatusCode::OK);
    assert_eq!(write(&base, Some("Bearer allowed"), true).await, StatusCode::FORBIDDEN);
    assert_eq!(read(&base, "Bearer allowed").await["allow_not_applicable_validation"], false);
}

#[tokio::test]
async fn stale_owner_claim_is_refused_by_the_auth_service_check() {
    let (_state, base) = fixture().await;
    assert_eq!(write(&base, Some("Bearer owner-token"), false).await, StatusCode::OK);
    // The token says owner; Auth Service's database says member.
    assert_eq!(write(&base, Some("Bearer stale-owner"), true).await, StatusCode::FORBIDDEN);
    assert_eq!(read(&base, "Bearer allowed").await["allow_not_applicable_validation"], false);
}

#[tokio::test]
async fn missing_token_cannot_change_the_switch() {
    let (_state, base) = fixture().await;
    assert_eq!(write(&base, None, true).await, StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn owner_of_another_workspace_cannot_change_the_switch() {
    let (_state, base) = fixture().await;
    assert_eq!(write(&base, Some("Bearer other-owner"), true).await, StatusCode::FORBIDDEN);
    assert_eq!(read(&base, "Bearer allowed").await["allow_not_applicable_validation"], false);
}

#[tokio::test]
async fn auth_service_roles_failure_refuses_the_write() {
    let (_state, base) = fixture().await;
    let status = write(&base, Some("Bearer broken-roles"), true).await;
    assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR);
    assert_eq!(read(&base, "Bearer allowed").await["allow_not_applicable_validation"], false);
}
