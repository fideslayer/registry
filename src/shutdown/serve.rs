use std::{
    future::{pending, poll_fn, Future, IntoFuture as _},
    io,
    pin::pin,
    task::Poll,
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
    poll_fn(|context| {
        if let Poll::Ready(result) = server.as_mut().poll(context) {
            return Poll::Ready(result.inspect_err(|error| error!(%error, "server failed")));
        }
        deadline.as_mut().poll(context).map(|()| {
            warn!(
                drain_timeout_ms = drain.as_millis(),
                "graceful shutdown timed out; dropping in-flight requests"
            );
            Err(io::Error::new(
                io::ErrorKind::TimedOut,
                "graceful shutdown timed out; in-flight requests were dropped",
            ))
        })
    })
    .await
}
