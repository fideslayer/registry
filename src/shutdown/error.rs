use std::{io, net::AddrParseError};

use thiserror::Error;

use crate::modules::api::service::ApiError;

/// Why the API server did not start, or did not stop cleanly.
#[derive(Debug, Error)]
pub enum RunError {
    /// The settings or the application state could not be built.
    #[error(transparent)]
    Config(#[from] ApiError),
    /// The bind address is not a socket address.
    #[error("invalid bind address: {0}")]
    Address(#[from] AddrParseError),
    /// The listener could not bind the address.
    #[error("cannot bind the listener: {0}")]
    Bind(#[source] io::Error),
    /// The telemetry exporter could not start.
    #[error("telemetry setup failed: {0}")]
    Telemetry(String),
    /// The async runtime could not start.
    #[error("cannot start the async runtime: {0}")]
    Runtime(#[source] io::Error),
    /// The server stopped with an error or dropped requests.
    #[error(transparent)]
    Serve(#[from] ShutdownError),
}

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
