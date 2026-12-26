use serde::Deserialize;
use uuid::Uuid;

/// The only attributes a browser span may carry.
#[derive(Debug, Default, Deserialize, utoipa::ToSchema)]
#[serde(deny_unknown_fields)]
pub(crate) struct SpanAttributes {
    /// `GET`, `HEAD`, `POST`, `PUT`, `PATCH`, `DELETE` or `OPTIONS`.
    #[serde(rename = "http.request.method")]
    pub(crate) method: Option<String>,
    /// 100 to 599.
    #[serde(rename = "http.response.status_code")]
    pub(crate) status: Option<u16>,
    /// A web page template or a Registry API path template.
    #[serde(rename = "http.route")]
    pub(crate) route: Option<String>,
    /// Agent run id.
    #[serde(rename = "runId")]
    #[schema(value_type = Option<String>, format = "uuid")]
    pub(crate) run_id: Option<Uuid>,
    /// Agent thread id.
    #[serde(rename = "threadId")]
    #[schema(value_type = Option<String>, format = "uuid")]
    pub(crate) thread_id: Option<Uuid>,
    /// Earlier agent thread id.
    #[serde(rename = "previousThreadId")]
    #[schema(value_type = Option<String>, format = "uuid")]
    pub(crate) previous_thread_id: Option<Uuid>,
    /// Client-measured duration.
    pub(crate) duration_ms: Option<u32>,
    /// Message count.
    pub(crate) message_count: Option<u32>,
    /// Expected count.
    pub(crate) expected_count: Option<u32>,
    /// Previous count.
    pub(crate) previous_count: Option<u32>,
    /// Content count.
    pub(crate) content_count: Option<u32>,
}

/// Fixed classification of a failure; no message or stack is accepted.
#[derive(Debug, Deserialize, utoipa::ToSchema)]
#[serde(deny_unknown_fields)]
pub(crate) struct SpanError {
    /// `unhandled_exception`, `unhandled_rejection`, `render_error`, `http_error`,
    /// `network_error`, `timeout`, `aborted`, `agent_runtime_load_failed`,
    /// `agent_run_failed`, `auth_token_failed` or `unknown`.
    pub(crate) code: String,
    /// `Error`, `TypeError`, `RangeError`, `ReferenceError`, `SyntaxError`, `URIError`,
    /// `EvalError`, `AggregateError`, `AbortError`, `TimeoutError`, `NetworkError`,
    /// `ChunkLoadError` or `Unknown`.
    #[serde(rename = "type")]
    pub(crate) kind: String,
}
