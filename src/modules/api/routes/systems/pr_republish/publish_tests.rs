//! A republish posts the check of every open pull request before it returns.
use std::sync::{Arc, Mutex};

use axum::{
    extract::Request,
    http::{Method, StatusCode},
    Json, Router,
};
use serde_json::{json, Value};

use super::super::github_key::test_app_key;
use crate::modules::api::service::{
    github_app_auth::GithubAppConfig, systems_service::pr_republish::pulls::republish,
};
use crate::modules::api::service_tests::pr_validations_test_support::{fixture, link, SYSTEM_ID};

/// Answers one GitHub call. Each open pull request has its own head commit. The list of the pull
/// requests is the first call kept, so `refused` 1 refuses the first check run post.
fn answer(
    request: &Request,
    open: usize,
    refused: usize,
    kept: &Mutex<Vec<String>>,
) -> (StatusCode, Json<Value>) {
    let path = request.uri().path();
    if path.ends_with("/installation") {
        return (StatusCode::OK, Json(json!({"id": 9})));
    }
    if path.ends_with("/access_tokens") {
        let token = json!({"token": "t", "expires_at": "2099-01-01T00:00:00Z"});
        return (StatusCode::OK, Json(token));
    }
    let mut kept = kept.lock().unwrap();
    kept.push(request.uri().to_string());
    if request.method() == Method::POST {
        if kept.len() == refused + 1 {
            return (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({})));
        }
        return (StatusCode::CREATED, Json(json!({})));
    }
    drop(kept);
    let pulls = (1..=open)
        .map(|number| json!({"number": number, "head": {"sha": format!("{number:040x}")}}))
        .collect();
    (StatusCode::OK, Json(Value::Array(pulls)))
}

/// Republishes one linked repository with `open` open pull requests. Returns the pull request list
/// call and the check run posts that GitHub had when the republish returned, with no extra wait.
async fn calls_at_return(open: usize, refused: usize) -> (String, Vec<String>) {
    let (state, base) = fixture().await;
    link(&base, SYSTEM_ID, "123", "owner/name").await;
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    let seen = Arc::new(Mutex::new(Vec::new()));
    let kept = Arc::clone(&seen);
    let router = Router::new().fallback(move |request: Request| {
        let kept = Arc::clone(&kept);
        async move { answer(&request, open, refused, &kept) }
    });
    tokio::spawn(async move { axum::serve(listener, router).await.unwrap() });
    let app = Box::leak(Box::new(GithubAppConfig {
        app_id: "1".to_string(),
        private_key: test_app_key().to_string(),
        api_url: format!("http://{address}"),
    }));
    assert!(republish(&state, SYSTEM_ID, app).await.is_ok());
    let mut calls = seen.lock().unwrap().clone();
    (calls.remove(0), calls)
}

const CHECK_RUNS: &str = "/repos/owner/name/check-runs";

#[tokio::test(flavor = "multi_thread")]
async fn republish_returns_after_every_check_is_posted() {
    let (_, posts) = calls_at_return(3, 0).await;
    assert_eq!(posts, [CHECK_RUNS; 3]);
}

#[tokio::test(flavor = "multi_thread")]
async fn republish_posts_up_to_100_checks() {
    let (list, posts) = calls_at_return(101, 0).await;
    assert_eq!(list, "/repos/owner/name/pulls?state=open&per_page=100");
    assert_eq!(posts, [CHECK_RUNS; 100]);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_refused_check_does_not_stop_the_others() {
    let (_, posts) = calls_at_return(3, 1).await;
    assert_eq!(posts, [CHECK_RUNS; 3]);
}
