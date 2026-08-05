use super::ApiError;

#[derive(Debug, Clone, Default)]
/// Settings for the private identity-verification service.
pub struct UserManagementSettings {
    /// Private base URL for the standalone auth service.
    pub auth_service_base_url: String,
    /// Shared service key used for API-to-auth-service calls.
    pub auth_service_api_key: String,
}

impl UserManagementSettings {
    /// Builds auth-service settings from environment variables.
    pub(crate) fn from_env() -> Result<Self, ApiError> {
        let settings = Self {
            auth_service_base_url: require_env("AUTH_SERVICE_BASE_URL")?
                .trim_end_matches('/')
                .to_string(),
            auth_service_api_key: require_env("AUTH_SERVICE_API_KEY")?,
        };
        settings.validate_for_startup()?;
        Ok(settings)
    }

    /// Validates auth-service settings before serving protected routes.
    pub(crate) fn validate_for_startup(&self) -> Result<(), ApiError> {
        require_setting("AUTH_SERVICE_BASE_URL", &self.auth_service_base_url)?;
        require_setting("AUTH_SERVICE_API_KEY", &self.auth_service_api_key)?;
        Ok(())
    }
}

fn require_env(key: &str) -> Result<String, ApiError> {
    let value = std::env::var(key).unwrap_or_default();
    require_setting(key, &value)?;
    Ok(value)
}

fn require_setting(key: &str, value: &str) -> Result<(), ApiError> {
    if value.trim().is_empty() {
        return Err(ApiError::Configuration(format!("{key} is required")));
    }
    Ok(())
}
