use std::io;

use thiserror::Error;

/// Why the server stopped without a clean shutdown.
#[derive(Debug, Error)]
pub enum ShutdownError {
    /// The drain limit passed while requests were still in flight.
    #[error("graceful shutdown timed out; in-flight requests were dropped")]
    DrainTimeout,
    /// The HTTP server failed.
    #[error("server failed: {0}")]
    Server(#[source] io::Error),
    /// A shutdown signal handler could not be installed.
    #[error("cannot install the {signal} shutdown handler: {source}")]
    SignalHandler {
        /// Name of the signal without a handler.
        signal: &'static str,
        /// Error from the operating system.
        source: io::Error,
    },
}
