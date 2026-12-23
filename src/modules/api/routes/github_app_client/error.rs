use thiserror::Error;

/// A failed GitHub App call. It keeps the HTTP status, so callers can tell a 404 from a 403.
#[derive(Debug, Error)]
#[error("{message}")]
pub(crate) struct GithubError {
    /// HTTP status of the GitHub answer; `None` when no answer came or the body was not usable.
    pub(crate) status: Option<u16>,
    /// The raw error text: the reqwest error (status and URL) or a response shape error.
    pub(crate) message: String,
}

impl From<reqwest::Error> for GithubError {
    fn from(error: reqwest::Error) -> Self {
        let message = if error.is_timeout() {
            format!("timed out waiting for GitHub: {error}")
        } else {
            error.to_string()
        };
        Self {
            status: error.status().map(|status| status.as_u16()),
            message,
        }
    }
}

impl From<String> for GithubError {
    fn from(message: String) -> Self {
        Self {
            status: None,
            message,
        }
    }
}

impl From<GithubError> for String {
    fn from(error: GithubError) -> Self {
        error.message
    }
}
