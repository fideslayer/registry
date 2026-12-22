//! The drain after a shutdown signal is bounded.

use std::time::Duration;

use axum::{routing::get, Router};
use tokio::{
    io::AsyncWriteExt as _,
    net::{TcpListener, TcpStream},
    sync::mpsc,
    time::timeout,
};

use super::serve::serve;

/// A request that never ends must not keep the server running past the drain limit.
#[tokio::test]
async fn hanging_request_is_dropped_after_the_drain_limit() {
    let (entered, mut requests) = mpsc::channel(1);
    let app = Router::new().route(
        "/",
        get(move || async move {
            entered.send(()).await.unwrap();
            std::future::pending::<()>().await;
        }),
    );
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let client = tokio::spawn(async move {
        let mut stream = TcpStream::connect(addr).await.unwrap();
        let request = b"GET / HTTP/1.1\r\nHost: test\r\n\r\n";
        stream.write_all(request).await.unwrap();
        stream
    });
    let shutdown = async move { requests.recv().await.unwrap() };

    let served = serve(listener, app, shutdown, Duration::from_millis(100));

    timeout(Duration::from_secs(5), served)
        .await
        .expect("server stops after the drain limit")
        .unwrap();
    drop(client.await.unwrap());
}
