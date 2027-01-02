use std::sync::{Arc, Mutex};

use super::{check_body_for, PullTarget};
use crate::modules::api::service_tests::pr_validations_test_support::{fixture, SHA};

/// Log writer that keeps the output in memory, so a test can read it.
#[derive(Clone, Default)]
struct Logs(Arc<Mutex<Vec<u8>>>);
impl<'writer> tracing_subscriber::fmt::MakeWriter<'writer> for Logs {
    type Writer = tracing_subscriber::fmt::writer::MutexGuardWriter<'writer, Vec<u8>>;
    fn make_writer(&'writer self) -> Self::Writer {
        self.0.make_writer()
    }
    fn make_writer_for(&'writer self, _meta: &tracing::Metadata<'_>) -> Self::Writer {
        self.make_writer()
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn a_repository_no_system_links_is_dropped_at_error_level() {
    let (state, _base) = fixture().await;
    let logs = Logs::default();
    let subscriber = tracing_subscriber::fmt()
        .without_time()
        .with_ansi(false)
        .with_writer(logs.clone())
        .finish();
    let target = PullTarget {
        repository_id: "999".to_string(),
        repository: "owner/unlinked".to_string(),
        pr_number: 7,
        head_sha: SHA.to_string(),
    };
    let result =
        tracing::subscriber::with_default(subscriber, || check_body_for(&state, &target));
    assert!(result.expect("no error").is_none(), "no check is posted");
    let bytes = logs.0.lock().expect("log buffer").clone();
    let text = String::from_utf8(bytes).expect("utf8 log");
    assert!(
        text.lines().any(|line| line.starts_with("ERROR ")),
        "log level: {text}"
    );
    assert!(
        text.contains("not linked to exactly one System; no check"),
        "log message: {text}"
    );
}
