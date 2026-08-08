//! Binary entrypoint for the product API server.
//!
use std::{net::SocketAddr, sync::Arc};

use registry::modules::api::{
    routes::router::build_router,
    service::{AppState, Settings},
};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let settings = Settings::from_env()?;
    let addr: SocketAddr = settings.bind_addr.parse()?;
    let state = Arc::new(AppState::new(settings)?);
    let app = build_router(state);

    let listener = tokio::net::TcpListener::bind(addr).await?;
    println!("api listening on http://{addr}");
    axum::serve(listener, app).await?;
    Ok(())
}
