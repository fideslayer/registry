use std::{
    future::{pending, Future, IntoFuture as _},
    pin::pin,
    time::Duration,
};

use axum::Router;
use tokio::{net::TcpListener, sync::oneshot, time::sleep};
use tracing::{error, warn};

use super::error::ShutdownError;

/// Longest wait for in-flight requests after a shutdown signal.
pub const DRAIN_TIMEOUT: Duration = Duration::from_secs(5);

/// Serves `app` until `shutdown` ends, then waits at most `drain` for in-flight requests.
///
/// # Errors
///
/// Returns [`ShutdownError::Server`] when the server fails, and [`ShutdownError::DrainTimeout`] when
/// the drain limit drops in-flight requests.
#[expect(
    clippy::integer_division_remainder_used,
    reason = "tokio::select! expands to a modulo for its random start index; biased keeps the poll order"
)]
pub async fn serve<S>(
    listener: TcpListener,
    app: Router,
    shutdown: S,
    drain: Duration,
) -> Result<(), ShutdownError>
where
    S: Future<Output = ()> + Send + 'static,
{
    let (started, draining) = oneshot::channel();
    let graceful = axum::serve(listener, app).with_graceful_shutdown(async move {
        shutdown.await;
        if started.send(()).is_err() {
            error!("shutdown drain limit is not armed");
        }
    });
    let mut server = pin!(graceful.into_future());
    let mut deadline = pin!(async {
        if draining.await.is_ok() {
            sleep(drain).await;
        } else {
            pending::<()>().await;
        }
    });
    tokio::select! {
        biased;
        result = &mut server => result
            .inspect_err(|error| error!(%error, "server failed"))
            .map_err(ShutdownError::Server),
        () = &mut deadline => {
            warn!(
                drain_timeout_ms = drain.as_millis(),
                "graceful shutdown timed out; dropping in-flight requests"
            );
            Err(ShutdownError::DrainTimeout)
        }
    }
}
