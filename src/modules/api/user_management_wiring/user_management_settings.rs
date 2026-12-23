use super::ApiError;

#[derive(Debug, Clone, Default)]
/// Settings used to delegate bearer-token verification to Auth Service.
pub struct UserManagementSettings {
    /// Base URL for the private Auth Service API.
    pub auth_service_url: String,
    /// Shared key required by the private Auth Service verification endpoint.
    pub auth_service_api_key: String,
}

impl UserManagementSettings {
    /// Builds user-management settings from environment variables.
    pub(crate) fn from_env() -> Result<Self, ApiError> {
        let settings = Self {
            auth_service_url: require_env("AUTH_SERVICE_URL")
                .map(|value| value.trim_end_matches('/').to_string())?,
            auth_service_api_key: require_env("AUTH_SERVICE_API_KEY")?,
        };
        settings.validate_for_startup()?;
        Ok(settings)
    }

    /// Validates Auth Service settings before serving protected routes.
    pub(crate) fn validate_for_startup(&self) -> Result<(), ApiError> {
        require_setting("AUTH_SERVICE_URL", &self.auth_service_url)?;
        require_setting("AUTH_SERVICE_API_KEY", &self.auth_service_api_key)
    }
}

/// Performs the `require_env` internal operation.
fn require_env(key: &str) -> Result<String, ApiError> {
    let value = std::env::var(key).unwrap_or_default();
    require_setting(key, &value)?;
    Ok(value)
}

/// Performs the `require_setting` internal operation.
fn require_setting(key: &str, value: &str) -> Result<(), ApiError> {
    if value.trim().is_empty() {
        return Err(ApiError::Configuration(format!("{key} is required")));
    }
    Ok(())
}
