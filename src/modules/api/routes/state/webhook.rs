use super::AppState;

impl AppState {
    /// Sets the GitHub App webhook secret. Blank or missing means the webhook is off.
    #[must_use]
    pub fn with_webhook_secret(mut self, secret: Option<String>) -> Self {
        self.webhook_secret = secret
            .map(|value| value.trim().to_string())
            .filter(|value| !value.is_empty());
        self
    }
}
