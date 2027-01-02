//! Runs the final telemetry flushes side by side under one deadline and logs every loss.

use std::{
    sync::mpsc::{self, Receiver, RecvTimeoutError, Sender},
    thread,
    time::{Duration, Instant},
};

use opentelemetry_sdk::error::OTelSdkResult;
use tracing::{error, warn};

/// One signal name and the call that flushes and shuts down its provider.
pub(super) type Flush = (&'static str, Box<dyn FnOnce() -> OTelSdkResult + Send>);

/// The result that one flush thread sends back.
type Done = (&'static str, OTelSdkResult);

/// Flushes all signals in parallel and returns after at most `limit`.
pub(super) fn flush_all(flushes: Vec<Flush>, limit: Duration) {
    let (sender, receiver) = mpsc::channel();
    let waiting = flushes
        .into_iter()
        .filter_map(|flush| start(flush, sender.clone()))
        .collect();
    drop(sender);
    wait(waiting, &receiver, limit);
}

/// Starts one flush on its own thread; returns its signal name when the thread runs.
fn start((signal, flush): Flush, done: Sender<Done>) -> Option<&'static str> {
    thread::Builder::new()
        .spawn(move || {
            if done.send((signal, flush())).is_err() {
                warn!(signal, "telemetry flush ended after the deadline");
            }
        })
        .inspect_err(|error| {
            error!(signal, %error, "cannot start telemetry flush; pending data is lost");
        })
        .ok()
        .map(|_| signal)
}

/// Collects the results until the deadline and logs each failed or unfinished signal.
fn wait(mut waiting: Vec<&'static str>, receiver: &Receiver<Done>, limit: Duration) {
    let deadline = Instant::now() + limit;
    while !waiting.is_empty() {
        match receiver.recv_timeout(deadline.saturating_duration_since(Instant::now())) {
            Ok((signal, result)) => {
                waiting.retain(|name| *name != signal);
                if let Err(error) = result {
                    error!(signal, %error, "telemetry flush failed; pending data may be lost");
                }
            }
            Err(error) => {
                log_unfinished(&waiting, error, limit);
                waiting.clear();
            }
        }
    }
}

/// Logs every signal whose flush did not report back.
fn log_unfinished(waiting: &[&str], error: RecvTimeoutError, limit: Duration) {
    let flush_timeout_ms = limit.as_millis();
    for signal in waiting {
        match error {
            RecvTimeoutError::Timeout => error!(
                signal,
                flush_timeout_ms, "telemetry flush did not finish in time; pending data is lost"
            ),
            RecvTimeoutError::Disconnected => error!(
                signal,
                "telemetry flush thread stopped without a result; pending data is lost"
            ),
        }
    }
}
