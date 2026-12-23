use std::net::TcpListener;
use std::time::Duration;

use super::shared_http_client;

#[tokio::test]
async fn shared_client_gives_up_on_a_server_that_never_answers() {
    // The listener accepts connections into its backlog but never reads or answers them.
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind silent server");
    let address = listener.local_addr().expect("silent server address");
    let client = shared_http_client(Duration::from_millis(200)).expect("build client");

    let error = client
        .get(format!("http://{address}/"))
        .send()
        .await
        .expect_err("a silent server must not hang the call");

    assert!(error.is_timeout(), "expected a timeout, got: {error}");
    drop(listener);
}
