use super::super::system_delete_test_support::fixture;
use super::*;
use reqwest::StatusCode;
use serde_json::json;

async fn send(
    method: reqwest::Method,
    url: &str,
    token: &str,
    body: Option<Value>,
) -> (StatusCode, Value) {
    let mut request = reqwest::Client::new()
        .request(method, url)
        .bearer_auth(token);
    if let Some(body) = body {
        request = request.json(&body);
    }
    let response = request.send().await.unwrap();
    let status = response.status();
    (status, response.json().await.unwrap_or(Value::Null))
}

#[tokio::test(flavor = "multi_thread")]
async fn requirements_are_replaced_read_and_guarded() {
    let (state, base) = fixture().await;
    state
        .with_db(|db| save_flow_for_test(db, &flow_for_test()))
        .unwrap();
    let url = format!("{base}/flows/{}/evidence-requirements", flow_for_test().id);
    let put =
        |token: &'static str, body: Value| send(reqwest::Method::PUT, &url, token, Some(body));
    let list = json!([{"step_key": "render", "kind": "screenshot"}, {"step_key": "build", "kind": "build_log"}]);
    let (status, stored) = put("allowed", list).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(
        stored,
        json!([{"step_key": "build", "kind": "build_log"}, {"step_key": "render", "kind": "screenshot"}])
    );
    let (status, _) = put("allowed", json!([{"step_key": " ", "kind": "text"}])).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    let (status, _) = put("denied", json!([])).await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    let (_, read) = send(reqwest::Method::GET, &url, "allowed", None).await;
    assert_eq!(read.as_array().unwrap().len(), 2);
    let (_, cleared) = put("allowed", json!([])).await;
    assert_eq!(cleared, json!([]));
    let missing = format!("{base}/flows/nope/evidence-requirements");
    let (status, _) = send(reqwest::Method::GET, &missing, "allowed", None).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}
