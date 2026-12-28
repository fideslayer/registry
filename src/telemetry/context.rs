use std::{any::Any, fmt, time::Duration};

use axum::{
    body::Body,
    extract::MatchedPath,
    http::{header, HeaderMap, Request, Response, StatusCode},
};
use opentelemetry::{
    global,
    trace::{TraceContextExt, TraceId},
};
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

/// The 500 body of a handler panic: the API error body shape (`error`, `trace_id`), so a
/// support request can quote the trace code. Mirrors `ErrorResponse` in `modules/api/api.error.rs`.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct PanicErrorResponse;

/// Message for a panic: it names the failure class, not the panic payload.
const PANIC_MESSAGE: &str =
    "The server stopped this request after an internal failure. Try again later, or contact support.";

impl ResponseForPanic for PanicErrorResponse {
    type ResponseBody = Body;

    fn response_for_panic(&mut self, panic: Box<dyn Any + Send + 'static>) -> Response<Body> {
        let cause = panic
            .downcast_ref::<String>()
            .map(String::as_str)
            .or_else(|| panic.downcast_ref::<&str>().copied())
            .unwrap_or("unknown panic payload");
        // Same rule as ApiError: the span's trace id, or a random code when telemetry gives none.
        let trace_id = Span::current().context().span().span_context().trace_id();
        let trace_id = if trace_id == TraceId::INVALID {
            uuid::Uuid::new_v4().simple().to_string()
        } else {
            trace_id.to_string()
        };
        tracing::error!(trace_id = %trace_id, cause, "request panicked");
        let body = serde_json::json!({ "error": PANIC_MESSAGE, "trace_id": trace_id });
        let mut response = Response::new(Body::from(body.to_string()));
        *response.status_mut() = StatusCode::INTERNAL_SERVER_ERROR;
        response.headers_mut().insert(
            header::CONTENT_TYPE,
            header::HeaderValue::from_static("application/json"),
        );
        response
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
    DefaultOnFailure::default().on_failure(failure, latency, span);
}

/// Adds the current tracing span's W3C context to downstream HTTP headers.
pub(crate) fn inject_current_context(headers: &mut HeaderMap) {
    global::get_text_map_propagator(|propagator| {
        propagator.inject_context(&Span::current().context(), &mut HeaderInjector(headers));
    });
}
