use std::future::Future;

use tracing::{error, info};

use super::error::ShutdownError;

/// Installs the SIGTERM and Ctrl-C handlers and returns a future that ends on the first signal.
///
/// On non-Unix targets only Ctrl-C is handled.
///
/// # Errors
///
/// Returns [`ShutdownError::SignalHandler`], after logging it, when a handler cannot be installed.
#[cfg(unix)]
pub fn signals() -> Result<impl Future<Output = ()> + Send + 'static, ShutdownError> {
    use tokio::signal::unix::{signal, SignalKind};

    let install = |kind: SignalKind, name: &'static str| {
        signal(kind).map_err(|source| handler_error(name, source))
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
/// Returns [`ShutdownError::SignalHandler`], after logging it, when the handler cannot be installed.
#[cfg(not(unix))]
pub fn signals() -> Result<impl Future<Output = ()> + Send + 'static, ShutdownError> {
    let mut interrupt =
        tokio::signal::windows::ctrl_c().map_err(|source| handler_error("ctrl-c", source))?;
    Ok(async move {
        if interrupt.recv().await.is_some() {
            info!(signal = "ctrl-c", "shutdown signal received");
        } else {
            error!(signal = "ctrl-c", "signal stream closed; shutting down");
        }
    })
}

/// Logs a handler that could not be installed and returns the typed error.
fn handler_error(signal: &'static str, source: std::io::Error) -> ShutdownError {
    error!(signal, error = %source, "cannot install shutdown signal handler");
    ShutdownError::SignalHandler { signal, source }
}
