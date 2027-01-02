use std::{any::Any, fmt, time::Duration};

use axum::{
    body::Body,
    extract::MatchedPath,
    http::{HeaderMap, Request, Response},
    response::IntoResponse,
};
use opentelemetry::global;
use opentelemetry_http::{HeaderExtractor, HeaderInjector};
use tower::layer::util::Stack;
use tower_http::{
    catch_panic::{CatchPanicLayer, ResponseForPanic},
    classify::{
        ClassifiedResponse, ClassifyEos, ClassifyResponse, ServerErrorsFailureClass,
        SharedClassifier,
    },
    trace::{
        DefaultOnBodyChunk, DefaultOnEos, DefaultOnFailure, DefaultOnRequest, DefaultOnResponse,
        OnFailure, OnResponse, TraceLayer,
    },
};
use tracing::{debug, field::Empty, info_span, Span};
use tracing_opentelemetry::OpenTelemetrySpanExt;

use crate::modules::api::service::ApiError;

/// The Registry's HTTP trace layer: request spans that carry the response status.
///
/// `CatchPanicLayer` sits inside the trace layer, so a handler panic becomes a 500 response
/// that still reaches `on_response`.
pub(crate) type RequestTraceLayer = Stack<
    CatchPanicLayer<PanicErrorResponse>,
    TraceLayer<
        SharedClassifier<RegistryResponseClassifier>,
        fn(&Request<Body>) -> Span,
        DefaultOnRequest,
        RecordResponse,
        DefaultOnBodyChunk,
        DefaultOnEos,
        fn(ServerErrorsFailureClass, Duration, &Span),
    >,
>;

/// The 500 response of a handler panic: the same body and trace code as any `ApiError`.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct PanicErrorResponse;

impl ResponseForPanic for PanicErrorResponse {
    type ResponseBody = Body;

    /// The panic payload is dropped here: it may hold request data, so it never reaches a response or log.
    fn response_for_panic(&mut self, _err: Box<dyn Any + Send + 'static>) -> Response<Body> {
        ApiError::Panic.into_response()
    }
}

/// Classifies like `ServerErrorsAsFailures`, but asks for end-of-stream classification on
/// non-5xx responses, so a body-stream error reaches `on_failure` (tower-http skips it otherwise).
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct RegistryResponseClassifier;

/// End-of-stream classifier for a non-5xx response; only a body-stream error is a failure.
#[derive(Clone, Copy, Debug)]
pub(crate) struct BodyStreamClassifier;

#[expect(
    clippy::missing_trait_methods,
    reason = "map_failure_class builds tower-http's crate-private MapFailureClass, so it cannot be overridden here"
)]
impl ClassifyResponse for RegistryResponseClassifier {
    type FailureClass = ServerErrorsFailureClass;
    type ClassifyEos = BodyStreamClassifier;

    fn classify_response<B>(
        self,
        res: &Response<B>,
    ) -> ClassifiedResponse<Self::FailureClass, Self::ClassifyEos> {
        if res.status().is_server_error() {
            ClassifiedResponse::Ready(Err(ServerErrorsFailureClass::StatusCode(res.status())))
        } else {
            ClassifiedResponse::RequiresEos(BodyStreamClassifier)
        }
    }

    fn classify_error<E>(self, error: &E) -> Self::FailureClass
    where
        E: fmt::Display + 'static,
    {
        ServerErrorsFailureClass::Error(error.to_string())
    }
}

#[expect(
    clippy::missing_trait_methods,
    reason = "map_failure_class builds tower-http's crate-private MapFailureClass, so it cannot be overridden here"
)]
impl ClassifyEos for BodyStreamClassifier {
    type FailureClass = ServerErrorsFailureClass;

    fn classify_eos(self, _trailers: Option<&HeaderMap>) -> Result<(), Self::FailureClass> {
        Ok(())
    }

    fn classify_error<E>(self, error: &E) -> Self::FailureClass
    where
        E: fmt::Display + 'static,
    {
        ServerErrorsFailureClass::Error(error.to_string())
    }
}

/// Builds the HTTP trace layer; failures keep the default ERROR log.
pub(crate) fn trace_layer() -> RequestTraceLayer {
    let make_span: fn(&Request<Body>) -> Span = request_span::<Body>;
    let on_failure: fn(ServerErrorsFailureClass, Duration, &Span) = record_failure;
    Stack::new(
        CatchPanicLayer::custom(PanicErrorResponse),
        TraceLayer::new(SharedClassifier::new(RegistryResponseClassifier))
            .make_span_with(make_span)
            .on_response(RecordResponse)
            .on_failure(on_failure),
    )
}

/// Builds an inbound server span from the caller's W3C trace context.
pub(crate) fn request_span<B>(request: &Request<B>) -> Span {
    let span = info_span!(
        "request",
        method = %request.method(),
        uri = %request.uri().path(),
        version = ?request.version(),
        http.route = Empty,
        http.response.status_code = Empty,
        otel.status_code = Empty,
    );
    if let Some(route) = request.extensions().get::<MatchedPath>() {
        span.record("http.route", route.as_str());
    }
    global::get_text_map_propagator(|propagator| {
        if span
            .set_parent(propagator.extract(&HeaderExtractor(request.headers())))
            .is_err()
        {
            debug!("request span already had an OpenTelemetry parent");
        }
    });
    span
}

/// `on_response` for any body type: `CatchPanicLayer` boxes the body, so the body type is not named here.
#[derive(Clone, Copy)]
pub(crate) struct RecordResponse;

impl<B> OnResponse<B> for RecordResponse {
    fn on_response(self, response: &Response<B>, latency: Duration, span: &Span) {
        record_response(response, latency, span);
    }
}

/// Records the response status; only 5xx marks the span as an error (OpenTelemetry HTTP server rule).
fn record_response<B>(response: &Response<B>, latency: Duration, span: &Span) {
    let status = response.status();
    // i64: tracing-opentelemetry exports unsigned fields as strings, breaking numeric TraceQL.
    span.record("http.response.status_code", i64::from(status.as_u16()));
    if status.is_server_error() {
        span.record("otel.status_code", "ERROR");
    }
    DefaultOnResponse::default().on_response(response, latency, span);
}

/// Marks the span as an error for failures `on_response` never sees, such as a body-stream error.
fn record_failure(failure: ServerErrorsFailureClass, latency: Duration, span: &Span) {
    span.record("otel.status_code", "ERROR");
    // A 5xx status is already logged once by `ApiError`, so only a body-stream error logs here.
    if let ServerErrorsFailureClass::Error(_) = failure {
        DefaultOnFailure::default().on_failure(failure, latency, span);
    }
}

/// Adds the current tracing span's W3C context to downstream HTTP headers.
pub(crate) fn inject_current_context(headers: &mut HeaderMap) {
    global::get_text_map_propagator(|propagator| {
        propagator.inject_context(&Span::current().context(), &mut HeaderInjector(headers));
    });
}
