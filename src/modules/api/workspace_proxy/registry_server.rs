use std::sync::Arc;

use crate::modules::api::service::AppState;

/// Starts a Registry server for workspace-proxy authorization tests.
pub(super) async fn spawn_registry_server(
    state: Arc<AppState>,
) -> (std::net::SocketAddr, tokio::task::JoinHandle<()>) {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("registry listener");
    let address = listener.local_addr().expect("registry address");
    let server = tokio::spawn(async move {
        axum::serve(
            listener,
            crate::modules::api::routes::router::build_router(state),
        )
        .await
        .expect("registry service");
    });
    (address, server)
}
