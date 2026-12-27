//! Checks that a silent GitHub ends a call with a named timeout.

use std::time::Duration;
use tokio::net::TcpListener;

use crate::modules::api::service::github_app_error::GithubFault;

/// A server that accepts and never answers must end the call with a timeout error.
#[tokio::test]
async fn a_silent_github_ends_with_a_named_timeout() {
    let listener = TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind a local port for the silent server");
    let addr = listener
        .local_addr()
        .expect("read the silent server address");
    tokio::spawn(async move {
        let (_held, _) = listener
            .accept()
            .await
            .expect("accept the test connection");
        std::future::pending::<()>().await;
    });

    let error = super::send_json_within(
        reqwest::Client::new().get(format!("http://{addr}/")),
        Duration::from_millis(200),
    )
    .await
    .expect_err("a silent GitHub must end the call with an error");

    assert!(
        error.status.is_none(),
        "a timeout has no HTTP status, got {:?}",
        error.status
    );
    assert_eq!(error.fault, GithubFault::Timeout);
    let text = error.to_string();
    assert!(
        text.starts_with("timed out waiting for GitHub"),
        "unexpected error message: {text}"
    );
}
