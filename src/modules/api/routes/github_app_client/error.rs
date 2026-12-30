use thiserror::Error;

/// The kind of a failed GitHub App call.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum GithubFault {
    /// GitHub did not answer in time.
    Timeout,
    /// No answer: connect, DNS, TLS or other send failure.
    Transport,
    /// GitHub answered with an HTTP error status.
    Status,
    /// GitHub answered, but the body does not decode or has an unexpected shape.
    BadAnswer,
}

/// A failed GitHub App call. It keeps the HTTP status, so callers can tell a 404 from a 403.
#[derive(Debug, Error)]
#[error("{}{message}", if matches!(.fault, GithubFault::Timeout) { "timed out waiting for GitHub: " } else { "" })]
pub(crate) struct GithubError {
    /// HTTP status of the GitHub answer; `None` when no answer came or the body was not usable.
    pub(crate) status: Option<u16>,
    /// The raw error text: the reqwest error (status and URL) or a response shape error.
    pub(crate) message: String,
    /// The kind of failure: timeout, transport, status or bad answer.
    pub(crate) fault: GithubFault,
}

impl From<reqwest::Error> for GithubError {
    fn from(error: reqwest::Error) -> Self {
        Self {
            status: error.status().map(|status| status.as_u16()),
            fault: if error.is_timeout() {
                GithubFault::Timeout
            } else if error.status().is_some() {
                GithubFault::Status
            } else if error.is_decode() {
                GithubFault::BadAnswer
            } else {
                GithubFault::Transport
            },
            message: error.to_string(),
        }
    }
}

impl From<String> for GithubError {
    fn from(message: String) -> Self {
        Self {
            status: None,
            message,
            fault: GithubFault::BadAnswer,
        }
    }
}

impl From<GithubError> for String {
    fn from(error: GithubError) -> Self {
        error.to_string()
    }
}
