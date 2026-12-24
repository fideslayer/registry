//! The drain after a shutdown signal is bounded, and lost work is reported.

use std::{env, fs, sync::Arc, time::Duration};

use axum::{routing::get, Router};
use tokio::{
    io::AsyncWriteExt as _,
    net::{TcpListener, TcpStream},
    sync::mpsc,
    time::timeout,
};

use super::{error::ShutdownError, serve::serve, watched_task::watched};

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

    let error = timeout(Duration::from_secs(5), served)
        .await
        .expect("server stops after the drain limit")
        .expect_err("dropped requests are a failure");
    assert!(matches!(error, ShutdownError::DrainTimeout), "{error}");
    drop(client.await.unwrap());
}

/// A runtime stop must log the background task that it cuts, and only that one.
#[test]
fn a_task_cut_by_the_runtime_stop_is_logged() {
    let log = env::temp_dir().join(format!("registry_task_{}.log", std::process::id()));
    let subscriber = tracing_subscriber::fmt()
        .with_ansi(false)
        .with_writer(Arc::new(fs::File::create(&log).unwrap()))
        .finish();

    tracing::subscriber::with_default(subscriber, || {
        let runtime = tokio::runtime::Builder::new_current_thread()
            .build()
            .unwrap();
        runtime.block_on(watched("finished-task", async {}));
        runtime.spawn(watched("cut-task", std::future::pending()));
        drop(runtime);
    });

    let output = fs::read_to_string(&log).unwrap();
    fs::remove_file(log).unwrap();
    assert!(output.contains("cut-task"), "{output}");
    assert!(!output.contains("finished-task"), "{output}");
}
