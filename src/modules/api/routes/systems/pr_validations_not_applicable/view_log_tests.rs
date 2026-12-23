//! The log level of a refused not-applicable read: a refusal is logged at INFO, and a server failure is left to the response, which logs it at ERROR.
use std::sync::{Arc, Mutex};

use crate::modules::api::service::ApiError;

/// Log writer that keeps the output in memory, so a test can read it.
#[derive(Clone, Default)]
struct Lines(Arc<Mutex<Vec<u8>>>);

impl<'writer> tracing_subscriber::fmt::MakeWriter<'writer> for Lines {
    type Writer = tracing_subscriber::fmt::writer::MutexGuardWriter<'writer, Vec<u8>>;
    fn make_writer(&'writer self) -> Self::Writer {
        self.0.make_writer()
    }
    fn make_writer_for(&'writer self, _meta: &tracing::Metadata<'_>) -> Self::Writer {
        self.make_writer()
    }
}

/// The log text that the refusal logging writes for `error`.
fn logged(error: &ApiError) -> String {
    let lines = Lines::default();
    let subscriber = tracing_subscriber::fmt()
        .without_time()
        .with_ansi(false)
        .with_writer(lines.clone())
        .finish();
    tracing::subscriber::with_default(subscriber, || super::log_refusal(error));
    let bytes = lines.0.lock().expect("log buffer").clone();
    String::from_utf8(bytes).expect("utf8 log")
}

#[test]
fn a_refused_read_is_logged_at_info() {
    let text = logged(&ApiError::NotFound);
    assert!(text.trim_start().starts_with("INFO "), "log level: {text}");
    assert!(text.contains("not-applicable read refused"), "{text}");
}

#[test]
fn a_server_failure_is_not_logged_at_info() {
    let text = logged(&ApiError::StatePoisoned);
    assert!(text.is_empty(), "server failure logged here: {text}");
}
