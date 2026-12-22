//! A failed or slow final flush is bounded and logged.

use std::{
    env, fs,
    sync::Arc,
    thread,
    time::{Duration, Instant},
};

use opentelemetry_sdk::error::OTelSdkError;

use crate::telemetry::flush::flush_all;

#[test]
fn failed_and_hanging_flushes_are_logged_within_the_limit() {
    let log = env::temp_dir().join(format!("registry_flush_{}.log", std::process::id()));
    let writer = Arc::new(fs::File::create(&log).unwrap());
    let subscriber = tracing_subscriber::fmt()
        .with_ansi(false)
        .with_writer(writer)
        .finish();
    let started = Instant::now();

    tracing::subscriber::with_default(subscriber, || {
        flush_all(
            vec![
                (
                    "traces",
                    Box::new(|| Err(OTelSdkError::InternalFailure("refused".into()))),
                ),
                (
                    "logs",
                    Box::new(|| {
                        thread::sleep(Duration::from_secs(60));
                        Ok(())
                    }),
                ),
            ],
            Duration::from_millis(200),
        );
    });
    let elapsed = started.elapsed();
    let subscriber = tracing_subscriber::fmt()
        .with_ansi(false)
        .with_writer(Arc::new(
            fs::OpenOptions::new().append(true).open(&log).unwrap(),
        ))
        .finish();
    tracing::subscriber::with_default(subscriber, || {
        let panics = Box::new(|| std::panic::resume_unwind(Box::new("flush panic")));
        flush_all(vec![("metrics", panics)], Duration::from_secs(5));
    });

    assert!(elapsed < Duration::from_secs(5));
    let output = fs::read_to_string(&log).unwrap();
    fs::remove_file(log).unwrap();
    assert!(output.contains("telemetry flush failed"), "{output}");
    assert!(
        output.contains("telemetry flush did not finish in time"),
        "{output}"
    );
    assert!(output.contains("stopped without a result"), "{output}");
}
