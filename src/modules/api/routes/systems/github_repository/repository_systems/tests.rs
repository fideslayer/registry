use super::repository_systems_test_support::{fixture, HIDDEN_ID, VIEWABLE_ID};
use super::system_github_repository_test_support::link;
use reqwest::StatusCode;
use serde_json::{json, Value};

/// Lists the Systems linked to one repository for the caller with `token`.
async fn listed(base: &str, repository_id: &str, token: Option<&str>) -> (StatusCode, Value) {
    let url = format!("{base}/github-repositories/{repository_id}/systems");
    let request = reqwest::Client::new().get(url);
    let request = match token {
        Some(token) => request.bearer_auth(token),
        None => request,
    };
    let response = request.send().await.unwrap();
    let status = response.status();
    (
        status,
        response.json::<Value>().await.unwrap_or(Value::Null),
    )
}

#[tokio::test(flavor = "multi_thread")]
async fn lists_only_the_linked_systems_the_caller_can_view() {
    let (_state, base) = fixture().await;
    link(&base, VIEWABLE_ID, "555", "owner/web").await;
    link(&base, HIDDEN_ID, "555", "owner/web").await;
    let viewer = listed(&base, "555", Some("viewer")).await;
    let expected = json!({"systems": [{"system_id": VIEWABLE_ID, "name": "Viewable"}]});
    assert_eq!(viewer, (StatusCode::OK, expected));
    let (status, all) = listed(&base, "555", Some("allowed")).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(all["systems"].as_array().unwrap().len(), 2);
}

#[tokio::test(flavor = "multi_thread")]
async fn visible_systems_are_listed_in_system_id_order() {
    let (_state, base) = fixture().await;
    // Link the higher id first so the listing order cannot come from insertion order.
    link(&base, HIDDEN_ID, "556", "owner/api").await;
    link(&base, VIEWABLE_ID, "556", "owner/api").await;
    let (status, all) = listed(&base, "556", Some("allowed")).await;
    assert_eq!(status, StatusCode::OK);
    let ids: Vec<&str> = all["systems"]
        .as_array()
        .unwrap()
        .iter()
        .map(|system| system["system_id"].as_str().unwrap())
        .collect();
    assert_eq!(ids, [VIEWABLE_ID, HIDDEN_ID]);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_link_on_a_hidden_system_reveals_nothing() {
    let (_state, base) = fixture().await;
    link(&base, HIDDEN_ID, "777", "owner/api").await;
    let empty = (StatusCode::OK, json!({"systems": []}));
    assert_eq!(listed(&base, "777", Some("viewer")).await, empty);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_repository_with_no_link_lists_nothing() {
    let (_state, base) = fixture().await;
    let empty = (StatusCode::OK, json!({"systems": []}));
    assert_eq!(listed(&base, "888", Some("viewer")).await, empty);
}

#[tokio::test(flavor = "multi_thread")]
async fn an_invalid_repository_id_is_a_bad_request() {
    let (_state, base) = fixture().await;
    for id in ["0555", "abc"] {
        let (status, _) = listed(&base, id, Some("viewer")).await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "id {id}");
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn unauthenticated_callers_are_refused_even_without_a_link() {
    let (_state, base) = fixture().await;
    link(&base, VIEWABLE_ID, "999", "owner/web").await;
    assert_eq!(listed(&base, "999", None).await.0, StatusCode::UNAUTHORIZED);
    assert_eq!(
        listed(&base, "999", Some("nobody")).await.0,
        StatusCode::UNAUTHORIZED
    );
    assert_eq!(
        listed(&base, "1000", None).await.0,
        StatusCode::UNAUTHORIZED
    );
}
