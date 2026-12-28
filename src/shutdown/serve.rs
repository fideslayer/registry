use std::{
    future::{pending, Future, IntoFuture as _},
    pin::pin,
    time::Duration,
};

use axum::{
    extract::{Request, State},
    middleware::{self, Next},
    response::{IntoResponse as _, Response},
    Router,
};
use tokio::{
    net::TcpListener,
    sync::{oneshot, watch},
    time::sleep,
};
use tracing::{error, warn};

use super::error::ShutdownError;
use crate::modules::api::service::ApiError;

/// Longest wait for in-flight requests after a shutdown signal.
pub const DRAIN_TIMEOUT: Duration = Duration::from_secs(5);

/// Time kept back from the drain limit, so an in-flight request gets its 503 before the close.
const REPLY_MARGIN: Duration = Duration::from_millis(500);

/// Serves `app` until `shutdown` ends, then waits at most `drain` for in-flight requests.
///
/// Requests still running at the limit get a 503 with a trace code before the server closes.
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
    let (cut_tx, cut_rx) = watch::channel(false);
    let app = app.layer(middleware::from_fn_with_state(cut_rx, answer_before_cut));
    let (started, draining) = oneshot::channel();
    let graceful = axum::serve(listener, app).with_graceful_shutdown(async move {
        shutdown.await;
        if started.send(()).is_err() {
            error!("shutdown drain limit is not armed");
        }
    });
    let mut server = pin!(graceful.into_future());
    let reply_margin = REPLY_MARGIN.min(drain);
    let mut deadline = pin!(async move {
        if draining.await.is_ok() {
            sleep(drain.saturating_sub(reply_margin)).await;
            warn!(
                drain_timeout_ms = drain.as_millis(),
                "graceful shutdown timed out; answering in-flight requests with 503"
            );
            cut_tx.send_replace(true);
            sleep(reply_margin).await;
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
            warn!("graceful shutdown timed out; dropping in-flight requests");
            Err(ShutdownError::DrainTimeout)
        }
    }
}

/// Runs a request until the drain limit cuts it. A cut request gets a 503 with a trace code.
async fn answer_before_cut(
    State(mut cut): State<watch::Receiver<bool>>,
    request: Request,
    next: Next,
) -> Response {
    tokio::select! {
        biased;
        Ok(_) = cut.wait_for(|cut| *cut) => ApiError::ShuttingDown.into_response(),
        response = next.run(request) => response,
    }
}
