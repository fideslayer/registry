use axum::{
    http::StatusCode,
    response::{IntoResponse, Response},
    Json,
};
use tracing::Span;

use super::{db_response, ApiError, ErrorResponse};

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let status = self.status();
        let mut body = ErrorResponse::new(self.code(), self.client_message());
        if let Self::NotFound(resource) = &self {
            body.resource = Some(*resource);
        }
        self.log(status, &body);
        (status, Json(body)).into_response()
    }
}

impl ApiError {
    /// Writes the one log line of this error, inside the request span.
    pub(super) fn log(&self, status: StatusCode, body: &ErrorResponse) {
        if let Self::Db(error) = self {
            db_response::log_db_error(error, &body.trace_id, &body.span_id);
        } else if status.is_server_error() || matches!(self, Self::ServiceKeyRejected | Self::SignInUnavailable) {
            self.log_fault(body);
        } else {
            self.log_refusal(status, body);
        }
    }

    /// Logs a fault of ours at error level and marks the request span.
    fn log_fault(&self, body: &ErrorResponse) {
        // A wrong service key answers 401 by contract, so the status alone does not mark the span.
        Span::current().record("otel.status_code", "ERROR");
        let (code, trace_id, span_id) = (body.code, &body.trace_id, &body.span_id);
        tracing::error!(error = ?self, ?code, %trace_id, %span_id, "request failed");
    }

    /// Logs a request that the caller can fix.
    fn log_refusal(&self, status: StatusCode, body: &ErrorResponse) {
        let (code, trace_id, span_id) = (body.code, &body.trace_id, &body.span_id);
        if let Self::Serde(error) = self {
            // The error text can quote stored values, so only its place is logged.
            let (category, line, column) = (error.classify(), error.line(), error.column());
            tracing::warn!(?category, line, column, ?code, %trace_id, %span_id, "request rejected");
        } else {
            tracing::info!(status = status.as_u16(), ?code, %trace_id, %span_id, "request rejected");
        }
    }
}
