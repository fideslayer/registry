//! Bounded graceful shutdown of the HTTP server on SIGTERM and Ctrl-C.
//!
//! The drain limit plus the runtime and telemetry limits stay below the 10 s platform grace time.

/// The typed shutdown errors.
pub mod error;
/// Serves until a shutdown future ends, with a bounded drain.
pub mod serve;
/// Waits for SIGTERM or Ctrl-C.
pub mod signals;
/// Logs background tasks that end without finishing.
pub(crate) mod watched_task;

#[cfg(test)]
mod tests;
