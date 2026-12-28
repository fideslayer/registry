//! Binary entrypoint for the product API server.
//!
use std::{net::SocketAddr, sync::Arc, time::Duration};

use registry::{
    modules::api::{
        routes::router::build_router,
        service::{github_app_config_warning, AppState, Settings},
    },
    shutdown::{
        error::RunError,
        serve::{serve, DRAIN_TIMEOUT},
        signals::signals,
    },
};
use tracing::{error, info};

/// Longest wait for blocking work after the server stops. Async tasks are dropped at their next await.
const RUNTIME_STOP_TIMEOUT: Duration = Duration::from_millis(500);

fn main() -> Result<(), RunError> {
    // Declared before the runtime ends, dropped after it: the flush sees the last spans and logs.
    let _telemetry = registry::telemetry::otlp::init("fideslayer-registry")
        .map_err(|error| RunError::Telemetry(error.to_string()))?;
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .map_err(RunError::Runtime)?;
    let result = runtime.block_on(run());
    // Logged here: after `main` returns, telemetry is gone and only stderr gets the error.
    if let Err(error) = &result {
        error!(%error, "Registry API stopped");
    }
    runtime.shutdown_timeout(RUNTIME_STOP_TIMEOUT);
    result
}

/// Builds the server and serves it until SIGTERM or Ctrl-C.
async fn run() -> Result<(), RunError> {
    github_app_config_warning::warn_if_half_set();
    let settings = Settings::from_env()?;
    let addr: SocketAddr = settings.bind_addr.parse()?;
    let webhook_secret = github_app_config_warning::webhook_secret();
    let state = Arc::new(AppState::new(settings)?.with_webhook_secret(webhook_secret));
    let app = build_router(state);

    let listener = tokio::net::TcpListener::bind(addr)
        .await
        .map_err(RunError::Bind)?;
    let stop = signals()?;
    info!(%addr, "Registry API listening");
    serve(listener, app, stop, DRAIN_TIMEOUT).await?;
    Ok(())
}
