use std::sync::{Arc, Mutex};

use axum::{extract::FromRequestParts, response::IntoResponse};
use opentelemetry::trace::{TraceContextExt, TracerProvider as _};
use opentelemetry_sdk::trace::SdkTracerProvider;
use serde_json::Value;
use tracing::info_span;
use tracing_opentelemetry::OpenTelemetrySpanExt;
use tracing_subscriber::layer::SubscriberExt;

use super::{ApiError, ApiQuery, SERVER_ERROR_MESSAGE, TOKEN_CHECK_MESSAGE};

/// Returns the status and the JSON body of an API error response.
pub(super) fn error_body(error: ApiError) -> (u16, Value) {
    let response = error.into_response();
    let status = response.status().as_u16();
    let runtime = tokio::runtime::Builder::new_current_thread()
        .build()
        .expect("runtime");
    let bytes = runtime
        .block_on(axum::body::to_bytes(response.into_body(), usize::MAX))
        .expect("response body");
    (status, serde_json::from_slice(&bytes).expect("json body"))
}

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

impl Logs {
    /// Returns the log text written so far.
    fn text(&self) -> String {
        String::from_utf8(self.0.lock().expect("log buffer").clone()).expect("utf8 log")
    }
}

#[test]
fn every_error_body_carries_a_trace_code() {
    for error in [
        ApiError::BadRequest("name is blank".to_string()),
        ApiError::NotFound,
        ApiError::Configuration("missing".to_string()),
    ] {
        let (_status, body) = error_body(error);
        let trace_id = body["trace_id"].as_str().expect("trace code");
        assert_eq!(trace_id.len(), 32, "{trace_id}");
        assert!(trace_id.chars().all(|digit| digit.is_ascii_hexdigit()), "{trace_id}");
    }
}

#[test]
fn refusals_say_what_was_refused_and_what_to_do_next() {
    let cases = [
        (ApiError::Unauthorized, 401, "Sign in again"),
        (ApiError::Forbidden, 403, "Ask a workspace owner"),
        (ApiError::SignedLinkRefused, 403, "Ask for a new link"),
        (ApiError::NotFound, 404, "Check the id"),
    ];
    for (error, status, next_step) in cases {
        let (code, body) = error_body(error);
        assert_eq!(code, status);
        let text = body["error"].as_str().expect("text");
        assert!(text.contains(next_step), "{text}");
    }
}

#[test]
fn a_token_check_failure_answers_503_with_the_token_message() {
    let (status, body) = error_body(ApiError::TokenCheck);
    assert_eq!(status, 503);
    assert_eq!(body["error"], TOKEN_CHECK_MESSAGE);
    assert!(body["error"].as_str().expect("text").contains("could not check the token"));
}

#[test]
fn a_server_failure_sends_the_plain_message_and_no_internal_text() {
    let internal = "AUTH_SERVICE_URL http://auth.internal:9000 is required";
    for error in [
        ApiError::Configuration(internal.to_string()),
        ApiError::Migration(internal.to_string()),
        ApiError::StatePoisoned,
    ] {
        let (status, body) = error_body(error);
        assert_eq!(status, 500);
        assert_eq!(body["error"], SERVER_ERROR_MESSAGE);
        assert!(!body["error"].as_str().expect("text").contains("auth.internal"));
    }
}

#[test]
fn a_server_error_logs_its_cause_under_the_body_trace_code() {
    let provider = SdkTracerProvider::builder().build();
    let logs = Logs::default();
    let subscriber = tracing_subscriber::registry()
        .with(tracing_opentelemetry::layer().with_tracer(provider.tracer("registry-test")))
        .with(
            tracing_subscriber::fmt::layer()
                .with_ansi(false)
                .with_writer(logs.clone()),
        );
    let (status, body, trace_id) = tracing::subscriber::with_default(subscriber, || {
        let span = info_span!("request");
        let trace_id = span.context().span().span_context().trace_id().to_string();
        let (status, body) = span.in_scope(|| {
            error_body(ApiError::Configuration("auth url is missing".to_string()))
        });
        (status, body, trace_id)
    });
    assert_eq!(status, 500);
    assert_eq!(body["trace_id"], trace_id.as_str());
    let text = logs.text();
    assert!(text.contains("request failed"), "{text}");
    assert!(text.contains("auth url is missing"), "{text}");
    assert!(text.contains(&trace_id), "{text}");
}

#[test]
fn a_client_error_is_not_logged_as_a_failure() {
    let logs = Logs::default();
    let subscriber = tracing_subscriber::fmt()
        .with_ansi(false)
        .with_writer(logs.clone())
        .finish();
    let (status, _body) = tracing::subscriber::with_default(subscriber, || {
        error_body(ApiError::BadRequest("name is blank".to_string()))
    });
    assert_eq!(status, 400);
    assert!(!logs.text().contains("request failed"));
}

#[test]
fn a_stored_row_that_cannot_be_read_is_a_logged_server_failure() {
    let parse = serde_json::from_str::<Value>("{").expect_err("invalid json");
    let (status, body) = error_body(ApiError::StoredData(parse));
    assert_eq!(status, 500);
    assert_eq!(body["error"], SERVER_ERROR_MESSAGE);
}

#[test]
fn a_lost_database_connection_names_the_database_and_no_driver_text() {
    let (status, body) = error_body(ApiError::DbConnect("connection refused".to_string()));
    assert_eq!(status, 500);
    let text = body["error"].as_str().expect("text");
    assert!(text.contains("could not reach its database"), "{text}");
    assert!(!text.contains("connection refused"), "{text}");
}

#[test]
fn a_failed_github_call_is_a_bad_gateway_with_no_github_text() {
    let (status, body) = error_body(ApiError::Upstream("secret-detail from GitHub".to_string()));
    assert_eq!(status, 502);
    assert_eq!(body["error"], SERVER_ERROR_MESSAGE);
}

#[test]
fn typed_lookup_refusals_are_caller_errors_with_their_own_text() {
    let cases = [
        (ApiError::AmbiguousCommit, "repository_id is required"),
        (ApiError::TooManyRepositories, "repository_id is required"),
        (ApiError::InvalidHeadSha, "40 lowercase hexadecimal characters"),
    ];
    for (error, text) in cases {
        let (status, body) = error_body(error);
        assert_eq!(status, 400);
        assert!(body["error"].as_str().expect("text").contains(text), "{body}");
    }
}

#[derive(serde::Deserialize)]
struct RequiredSha {
    #[serde(rename = "sha")]
    _sha: String,
}

#[test]
fn a_bad_query_string_gets_the_shared_error_body() {
    let runtime = tokio::runtime::Builder::new_current_thread()
        .build()
        .expect("runtime");
    let (mut parts, ()) = axum::http::Request::builder()
        .uri("/verdict")
        .body(())
        .expect("request")
        .into_parts();
    let rejection = runtime
        .block_on(ApiQuery::<RequiredSha>::from_request_parts(&mut parts, &()))
        .err()
        .expect("a missing sha is refused");
    let (status, body) = error_body(rejection);
    assert_eq!(status, 400);
    assert!(body["error"].as_str().expect("text").starts_with("bad request"));
    assert_eq!(body["trace_id"].as_str().expect("trace code").len(), 32);
}
