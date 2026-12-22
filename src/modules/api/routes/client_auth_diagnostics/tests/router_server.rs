use std::net::SocketAddr;

use super::router;

pub(super) async fn start() -> (SocketAddr, tokio::task::JoinHandle<()>) {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("listener");
    let address = listener.local_addr().expect("listener address");
    let server = tokio::spawn(async move {
        axum::serve(listener, router())
            .await
            .expect("diagnostic router serves");
    });
    (address, server)
}
