use jsonwebtoken::Algorithm;

use super::ApiError;

#[derive(Debug, Clone)]
/// User-management settings used to validate Auth0 JWTs.
pub struct UserManagementSettings {
    /// Expected issuer value for Auth0 JWTs.
    pub issuer: String,
    /// Expected API audience value for Auth0 JWTs.
    pub audience: String,
    /// Auth0 JWKS endpoint used outside tests.
    pub jwks_url: String,
    /// Optional inline JWKS JSON used by deterministic tests.
    pub jwks_json: Option<String>,
    /// Expected JWT signing algorithm, normally RS256 for Auth0.
    pub algorithm: String,
}

impl UserManagementSettings {
    /// Builds user-management settings from environment variables.
    pub(crate) fn from_env() -> Result<Self, ApiError> {
        let settings = Self {
            issuer: require_env("AUTH0_ISSUER")?,
            audience: require_env("AUTH0_AUDIENCE")?,
            jwks_url: env_or("AUTH0_JWKS_URL", ""),
            jwks_json: env_first(&["AUTH0_JWKS_JSON"]),
            algorithm: env_or("AUTH0_JWT_ALGORITHM", "RS256"),
        };
        settings.validate_for_startup()?;
        Ok(settings)
    }

    /// Validates production auth settings before serving protected routes.
    pub(crate) fn validate_for_startup(&self) -> Result<(), ApiError> {
        require_setting("AUTH0_ISSUER", &self.issuer)?;
        require_setting("AUTH0_AUDIENCE", &self.audience)?;
        if self
            .jwks_json
            .as_ref()
            .is_none_or(|value| value.trim().is_empty())
        {
            require_setting("AUTH0_JWKS_URL", &self.jwks_url)?;
            if self.algorithm != "RS256" {
                return Err(ApiError::Configuration(
                    "AUTH0_JWT_ALGORITHM must be RS256 outside inline JWKS tests".to_string(),
                ));
            }
        }
        self.algorithm()?;
        Ok(())
    }

    pub(crate) fn algorithm(&self) -> Result<Algorithm, ApiError> {
        match self.algorithm.as_str() {
            "RS256" => Ok(Algorithm::RS256),
            "HS256" => Ok(Algorithm::HS256),
            _ => Err(ApiError::Configuration(format!(
                "unsupported AUTH0_JWT_ALGORITHM {}",
                self.algorithm
            ))),
        }
    }
}

impl Default for UserManagementSettings {
    fn default() -> Self {
        Self {
            issuer: String::new(),
            audience: String::new(),
            jwks_url: String::new(),
            jwks_json: None,
            algorithm: "RS256".to_string(),
        }
    }
}

fn env_or(key: &str, fallback: &str) -> String {
    std::env::var(key).unwrap_or_else(|_| fallback.to_string())
}

fn require_env(key: &str) -> Result<String, ApiError> {
    let value = env_or(key, "");
    require_setting(key, &value)?;
    Ok(value)
}

fn require_setting(key: &str, value: &str) -> Result<(), ApiError> {
    if value.trim().is_empty() {
        return Err(ApiError::Configuration(format!("{key} is required")));
    }
    Ok(())
}

fn env_first(keys: &[&str]) -> Option<String> {
    keys.iter().find_map(|key| {
        std::env::var(key)
            .ok()
            .filter(|value| !value.trim().is_empty())
    })
}
