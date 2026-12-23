use std::{
    future::{pending, Future, IntoFuture as _},
    io,
    pin::pin,
    time::Duration,
};

use axum::Router;
use tokio::{net::TcpListener, sync::oneshot, time::sleep};
use tracing::{error, warn};

/// Longest wait for in-flight requests after a shutdown signal.
pub const DRAIN_TIMEOUT: Duration = Duration::from_secs(5);

/// Serves `app` until `shutdown` ends, then waits at most `drain` for in-flight requests.
///
/// # Errors
///
/// Returns an error when the server fails, or when the drain limit drops in-flight requests.
#[expect(
    clippy::integer_division_remainder_used,
    reason = "tokio::select! expands to a modulo for its random start index; biased keeps the poll order"
)]
pub async fn serve<S>(
    listener: TcpListener,
    app: Router,
    shutdown: S,
    drain: Duration,
) -> io::Result<()>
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
        result = &mut server => result.inspect_err(|error| error!(%error, "server failed")),
        () = &mut deadline => {
            warn!(
                drain_timeout_ms = drain.as_millis(),
                "graceful shutdown timed out; dropping in-flight requests"
            );
            Err(io::Error::new(
                io::ErrorKind::TimedOut,
                "graceful shutdown timed out; in-flight requests were dropped",
            ))
        }
    }
}
