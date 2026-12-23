use std::{future::Future, io};

#[cfg(unix)]
use tracing::error;
use tracing::info;

/// Installs the SIGTERM and Ctrl-C handlers and returns a future that ends on the first signal.
///
/// On non-Unix targets only Ctrl-C is handled.
///
/// # Errors
///
/// Returns an error, after logging it, when a handler cannot be installed.
#[cfg(unix)]
pub fn signals() -> io::Result<impl Future<Output = ()> + Send + 'static> {
    use tokio::signal::unix::{signal, SignalKind};

    let install = |kind: SignalKind, name: &'static str| {
        signal(kind).inspect_err(|error| {
            error!(signal = name, %error, "cannot install shutdown signal handler");
        })
    };
    let mut terminate = install(SignalKind::terminate(), "SIGTERM")?;
    let mut interrupt = install(SignalKind::interrupt(), "SIGINT")?;
    Ok(async move {
        #[expect(
            clippy::integer_division_remainder_used,
            reason = "tokio::select! expands to a modulo for its random start index; biased keeps the poll order"
        )]
        let (name, received) = tokio::select! {
            biased;
            received = terminate.recv() => ("SIGTERM", received),
            received = interrupt.recv() => ("SIGINT", received),
        };
        if received.is_some() {
            info!(signal = name, "shutdown signal received");
        } else {
            error!(signal = name, "signal stream closed; shutting down");
        }
    })
}

/// Installs the Ctrl-C handler and returns a future that ends on the first Ctrl-C.
///
/// # Errors
///
/// Returns an error when the handler cannot be installed.
#[cfg(not(unix))]
pub fn signals() -> io::Result<impl Future<Output = ()> + Send + 'static> {
    Ok(async {
        if tokio::signal::ctrl_c().await.is_ok() {
            info!(signal = "ctrl-c", "shutdown signal received");
        }
    })
}
