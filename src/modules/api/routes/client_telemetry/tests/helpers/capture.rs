use std::{
    sync::{Arc, Mutex},
    time::Duration,
};

use opentelemetry::Context;
use opentelemetry_sdk::{
    error::OTelSdkResult,
    trace::{Span, SpanData, SpanProcessor},
    Resource,
};

/// A span processor that keeps what it gets.
#[derive(Clone, Debug, Default)]
pub(crate) struct Capture {
    /// Finished spans.
    spans: Arc<Mutex<Vec<SpanData>>>,
    /// The resource the sink set.
    pub(crate) resource: Arc<Mutex<Option<Resource>>>,
}

impl Capture {
    /// The captured spans.
    pub(crate) fn spans(&self) -> Vec<SpanData> {
        self.spans.lock().expect("spans").clone()
    }
}

#[expect(
    clippy::missing_trait_methods,
    reason = "test capture only needs on_end and set_resource"
)]
impl SpanProcessor for Capture {
    fn on_start(&self, _span: &mut Span, _context: &Context) {}

    fn on_end(&self, span: SpanData) {
        self.spans.lock().expect("spans").push(span);
    }

    fn force_flush(&self) -> OTelSdkResult {
        Ok(())
    }

    fn shutdown_with_timeout(&self, _timeout: Duration) -> OTelSdkResult {
        Ok(())
    }

    fn set_resource(&mut self, resource: &Resource) {
        *self.resource.lock().expect("resource") = Some(resource.clone());
    }
}

/// Captured stdout.
#[derive(Clone)]
pub(crate) struct Stdout(pub(crate) Arc<Mutex<Vec<u8>>>);

impl Stdout {
    /// Everything written so far.
    pub(crate) fn text(&self) -> String {
        String::from_utf8(self.0.lock().expect("stdout").clone()).expect("utf-8")
    }
}

#[expect(
    clippy::missing_trait_methods,
    reason = "test stdout only needs make_writer"
)]
impl<'writer> tracing_subscriber::fmt::MakeWriter<'writer> for Stdout {
    type Writer = tracing_subscriber::fmt::writer::MutexGuardWriter<'writer, Vec<u8>>;

    fn make_writer(&'writer self) -> Self::Writer {
        self.0.make_writer()
    }
}
