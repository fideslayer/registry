//! Checks that a silent GitHub read ends and a check-run write has no time limit.

use crate::modules::api::service::github_app_http::send_json;
use std::time::Duration;
use tokio::net::TcpListener;

/// Binds a local port that accepts no connection and returns it with its URL.
async fn silent_github() -> (TcpListener, String) {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://{}", listener.local_addr().unwrap());
    (listener, url)
}

/// A silent GitHub read ends with an error.
#[tokio::test]
async fn a_silent_github_read_ends_with_an_error() {
    let (_silent, url) = silent_github().await;
    let error = tokio::time::timeout(
        Duration::from_secs(30),
        send_json(reqwest::Client::new().get(url)),
    )
    .await
    .expect("the request never ended")
    .expect_err("a timeout");
    assert!(error.message.contains("timed out"));
}

/// A check-run write keeps waiting past the read limit.
#[tokio::test]
async fn a_check_run_write_has_no_time_limit() {
    let (_silent, url) = silent_github().await;
    let result = tokio::time::timeout(
        Duration::from_secs(17),
        send_json(reqwest::Client::new().post(format!("{url}/repos/owner/name/check-runs"))),
    )
    .await;
    assert!(result.is_err());
}
