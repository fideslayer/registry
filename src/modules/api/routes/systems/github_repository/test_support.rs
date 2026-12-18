use reqwest::{Method, StatusCode};
use serde_json::{json, Value};

/// Sends a JSON PUT with a bearer token and asserts the response status.
pub(super) async fn put(url: &str, token: &str, body: Value, code: StatusCode) {
    let request = reqwest::Client::new()
        .put(url)
        .bearer_auth(token)
        .json(&body);
    assert_eq!(request.send().await.unwrap().status(), code);
}

/// Sends a bodiless request with a bearer token and asserts the response status.
pub(super) async fn bare(method: Method, url: &str, token: &str, code: StatusCode) {
    let request = reqwest::Client::new()
        .request(method, url)
        .bearer_auth(token);
    assert_eq!(request.send().await.unwrap().status(), code);
}

/// Links a System to a GitHub repository through the existing link endpoint.
pub(crate) async fn link(base: &str, system_id: &str, repository_id: &str, repository: &str) {
    let url = format!("{base}/systems/{system_id}/github-repository");
    let body = json!({"repository_id": repository_id, "repository": repository});
    put(&url, "allowed", body, reqwest::StatusCode::OK).await;
}
