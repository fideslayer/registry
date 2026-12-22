use std::{
    future::{poll_fn, Future},
    io,
    task::Poll,
};

use tokio::signal::unix::{signal, Signal, SignalKind};
use tracing::{error, info};

/// Installs the SIGTERM and Ctrl-C handlers and returns a future that ends on the first signal.
///
/// # Errors
///
/// Returns an error, after logging it, when a handler cannot be installed.
pub fn signals() -> io::Result<impl Future<Output = ()> + Send + 'static> {
    let mut terminate = install(SignalKind::terminate(), "SIGTERM")?;
    let mut interrupt = install(SignalKind::interrupt(), "SIGINT")?;
    Ok(async move {
        let (name, received) = poll_fn(|context| match terminate.poll_recv(context) {
            Poll::Ready(received) => Poll::Ready(("SIGTERM", received)),
            Poll::Pending => interrupt
                .poll_recv(context)
                .map(|received| ("SIGINT", received)),
        })
        .await;
        if received.is_some() {
            info!(signal = name, "shutdown signal received");
        } else {
            error!(signal = name, "signal stream closed; shutting down");
        }
    })
}

/// Installs one signal handler and logs a failure.
fn install(kind: SignalKind, name: &'static str) -> io::Result<Signal> {
    signal(kind).inspect_err(|error| {
        error!(signal = name, %error, "cannot install shutdown signal handler");
    })
}
