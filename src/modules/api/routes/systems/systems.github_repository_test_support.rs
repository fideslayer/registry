use reqwest::{Method, StatusCode};
use serde_json::Value;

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
