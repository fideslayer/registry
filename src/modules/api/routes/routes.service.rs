use super::ApiError;
use std::path::PathBuf;

use super::routes_settings_environment::{
    database_url, env_bool, env_first, env_or, langsmith_api_url, parse_cors_allowed_origins,
};
use super::routes_web_app_url::web_app_base;

#[derive(Debug, Clone)]
/// Settings data used by the product API server.
pub struct Settings {
    /// Bind addr value for this API data type.
    pub bind_addr: String,
    /// `PostgreSQL` connection URL for Registry state.
    pub database_url: String,

    /// Artifacts dir value for this API data type.
    pub artifacts_dir: PathBuf,
    /// Manager base url value for this API data type.
    pub manager_base_url: String,
    /// API base url forwarded to production runners for callbacks.
    pub api_base_url: String,
    /// `LangSmith` API key value for trace lookup.
    pub langsmith_api_key: Option<String>,
    /// `LangSmith` API url value for trace lookup.
    pub langsmith_api_url: String,
    /// Whether read-only MCP inspection tools are enabled.
    pub mcp_readonly_tools_enabled: bool,
    /// Whether mutating MCP tools are enabled.
    pub mcp_mutating_tools_enabled: bool,
    /// Whether MCP requests must include the configured API key.
    pub mcp_require_auth: bool,
    /// API key used by trusted centralized MCP clients.
    pub mcp_api_key: Option<String>,
    /// Shared secret that verifies trusted gateway identity contexts.
    pub mcp_gateway_context_secret: Option<String>,
    /// Auth Service delegation settings for user-management verification.
    pub user_management: super::UserManagementSettings,
    /// Browser origins allowed to call the protected API.
    pub cors_allowed_origins: Vec<String>,
    /// Web app base for run page links; `None` unless `WEB_APP_URL` is a valid https URL.
    pub web_app_url: Option<String>,
}

impl Settings {
    /// Builds API settings from environment variables.
    ///
    /// # Errors
    ///
    /// Returns an error if required MCP configuration is missing.
    pub fn from_env() -> Result<Self, ApiError> {
        crate::modules::api::service::validate_signing_key_env()?;
        let settings = Self {
            bind_addr: env_or("API_BIND_ADDR", "127.0.0.1:8787"),
            database_url: database_url(env_first(&["API_DATABASE_URL"]).as_deref()),

            artifacts_dir: PathBuf::from(env_or("API_ARTIFACTS_DIR", "data/artifacts")),
            manager_base_url: env_or("API_MANAGER_BASE_URL", "http://127.0.0.1:5790")
                .trim_end_matches('/')
                .to_string(),
            api_base_url: env_or("API_BASE_URL", "http://127.0.0.1:8787")
                .trim_end_matches('/')
                .to_string(),
            langsmith_api_key: env_first(&[
                "LANGSMITH_PI_API_KEY",
                "LANGSMITH_API_KEY",
                "LANGCHAIN_API_KEY",
            ]),
            langsmith_api_url: langsmith_api_url(
                env_first(&[
                    "LANGSMITH_PI_ENDPOINT",
                    "LANGSMITH_ENDPOINT",
                    "LANGCHAIN_ENDPOINT",
                ])
                .as_deref(),
            ),
            mcp_readonly_tools_enabled: env_bool("MCP_READONLY_TOOLS_ENABLED", true),
            mcp_mutating_tools_enabled: env_bool("MCP_MUTATING_TOOLS_ENABLED", false),
            mcp_require_auth: env_bool("MCP_REQUIRE_AUTH", false),
            mcp_api_key: env_first(&["MCP_API_KEY"]),
            mcp_gateway_context_secret: env_first(&["MCP_GATEWAY_CONTEXT_SECRET"]),
            user_management: super::UserManagementSettings::from_env()?,
            cors_allowed_origins: parse_cors_allowed_origins(
                env_first(&["API_CORS_ALLOWED_ORIGINS"]).as_deref(),
            )?,
            web_app_url: web_app_base(env_first(&["WEB_APP_URL"]).as_deref()),
        };
        super::validate_mcp_settings(&settings)?;
        Ok(settings)
    }
}
